/* Test-only linear bus for the workshop's Musashi, never linked into the ROM.
 * Execute one Rust frame at a time with the same vblank and inputs. A frame
 * that runs long must not alter the comparison's simulated timeline. */
#include "m68k.h"
#include <assert.h>
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    unsigned char mem[0x410000];
    unsigned short vram[65536], ptr, step;
    void *context;
    unsigned frame, state, peak, late, frames;
    unsigned long long cycles;
} Machine;

static Machine reference, candidate, *bus;
static jmp_buf done;

unsigned m68k_read_memory_8(unsigned a) {
    assert(a < sizeof bus->mem);
    return bus->mem[a];
}
unsigned m68k_read_memory_16(unsigned a) {
    assert(!(a & 1));
    return (m68k_read_memory_8(a)<<8) | m68k_read_memory_8(a+1);
}
unsigned m68k_read_memory_32(unsigned a) {
    return (m68k_read_memory_16(a)<<16) | m68k_read_memory_16(a+2);
}
void m68k_write_memory_8(unsigned a, unsigned v) {
    assert(a < sizeof bus->mem);
    bus->mem[a]=v;
}
void m68k_write_memory_16(unsigned a, unsigned v) {
    assert(!(a & 1));
    switch (a) {
    case 0x3c0000: bus->ptr=v; break;
    case 0x3c0004: bus->step=v; break;
    case 0x3c0002: bus->vram[bus->ptr]=v; bus->ptr+=bus->step; break;
    default: m68k_write_memory_8(a,v>>8); m68k_write_memory_8(a+1,v);
    }
}
void m68k_write_memory_32(unsigned a, unsigned v) {
    m68k_write_memory_16(a,v>>16);
    m68k_write_memory_16(a+2,v);
}
int geo_m68k_int_ack(int level) { (void)level; return -1; }

static void hook(unsigned pc) {
    if (pc==0x700) longjmp(done,1);
    assert(pc<0x100000);
}
static unsigned run(unsigned pc) {
    m68k_set_reg(M68K_REG_PC,pc);
    m68k_set_reg(M68K_REG_SP,0x10f2fc);
    m68k_write_memory_32(0x10f2fc,0x700);
    if (!setjmp(done)) {
        m68k_execute(10000000);
        abort();
    }
    return m68k_cycles_run();
}
static void load(Machine *m, char **args) {
    bus=m;
    FILE *f=fopen(args[0],"rb");
    assert(f);
    size_t size=fread(m->mem,1,1048576,f);
    fclose(f);
    unsigned start=atoi(args[4]), bytes=atoi(args[5]);
    assert(start+bytes<=size && bytes<=0xc000);
    memcpy(m->mem+0x101000,m->mem+start,bytes);
    m->step=1;
    m->frame=atoi(args[2]);
    m->state=atoi(args[3]);
    m68k_init();
    m68k_set_cpu_type(M68K_CPU_TYPE_68000);
    m68k_pulse_reset();
    m68k_execute(1);
    m68k_set_reg(M68K_REG_SR,0x2700);
    m68k_set_instr_hook_callback(hook);
    run(atoi(args[1]));
    m->context=malloc(m68k_context_size());
    assert(m->context);
    m68k_get_context(m->context);
}
// Optional candidate-only checks after each full M68000 simulation step.
// Work in physical coordinates. Poses on screen can legitimately occlude.
static int check_motion;
static unsigned prev_z[20];
static int prev_x[20];
// The race order uses normalized odometers. Check the collision distances
// with full precision in FLEET, independently of screen scale.
static unsigned fleet, period;
static void motion(unsigned state, unsigned tick) {
    unsigned players=m68k_read_memory_16(state+4);
    int lap=m68k_read_memory_16(period)*8192;
    assert(lap>0);
    for (unsigned i=0;i<20;i++) {
        unsigned p=state+16+i*16;
        unsigned z=m68k_read_memory_16(p);
        int x=(short)m68k_read_memory_16(p+2);
        if(tick>150){
            assert(z>=prev_z[i] && z-prev_z[i]<=15);
            if(i>=players)assert(abs(x-prev_x[i])<=8);
        }
        prev_z[i]=z;
        prev_x[i]=x;
        if(m68k_read_memory_16(p+14))continue;
        int raw=m68k_read_memory_32(fleet+14*i);
        if(i>=players){
            if(i<19 && !m68k_read_memory_16(p+30))
                assert((int)m68k_read_memory_32(fleet+14*(i+1))-raw>=16384);
            continue;
        }
        for(unsigned j=players;j<20;j++){
            if(m68k_read_memory_16(state+30+16*j))continue;
            int dz=(int)m68k_read_memory_32(fleet+14*j)-raw;
            dz%=lap;
            if(dz>lap/2)dz-=lap;
            if(dz< -lap/2)dz+=lap;
            if(abs(dz)>=8192)continue;
            int dx=(short)m68k_read_memory_16(fleet+14*i+12)-
                   (short)m68k_read_memory_16(fleet+14*j+12);
            assert(abs(dx)>=64);
        }
    }
}
static void advance(Machine *m, unsigned keys) {
    bus=m;
    m68k_set_context(m->context);
    m68k_write_memory_8(0x300000,~keys);
    m68k_write_memory_8(0x340000,~(keys>>8));
    m68k_write_memory_16(0x100200,m68k_read_memory_16(0x100200)+1);
    unsigned t=m68k_read_memory_16(m->state+6);
    unsigned elapsed=run(m->frame);
    if (check_motion && m==&candidate && t>=149 &&
        m68k_read_memory_16(m->state+6)==t+1) motion(m->state,t+1);
    if (t>=150 && m68k_read_memory_16(m->state+6)!=t) {
        m->cycles+=elapsed;
        ++m->frames;
        if (elapsed>m->peak) m->peak=elapsed;
        if (elapsed>=202752) ++m->late;
    }
    m68k_get_context(m->context);
}
static int game, refresh, solo_tachometer, cockpit;
// Compare exact bitplanes when tile slots change. Other attributes, including
// the palette and the flip flags, must still agree. Never mutate the bus.
static unsigned char *planes[2];
static size_t sizes[2];
static unsigned tile_at(const unsigned short *pair) {
    return pair[0] | ((pair[1]&0xf0u)<<12);
}
static int video_diff(void) {
    unsigned short *a=reference.vram,*b=candidate.vram;
    if (!planes[0]) return memcmp(a,b,sizeof reference.vram);
    for (unsigned i=0;i<0x6000;i+=2) {
        unsigned x=tile_at(a+i)*128, y=tile_at(b+i)*128;
        if (((a[i+1]^b[i+1]) & 0xff0f) || x+128>sizes[0] || y+128>sizes[1] ||
            memcmp(planes[0]+x,planes[1]+y,128)) {
            fprintf(stderr,"SCB1 column %u row %u tile %u/%u attr %04x/%04x\n",
                    i/64,(i%64)/2,x/128,y/128,a[i+1],b[i+1]);
            return 1;
        }
    }
    for (unsigned i=0x6000;i<65536;i++) if (a[i]!=b[i]) {
        fprintf(stderr,"VRAM %04x: %04x/%04x\n",i,a[i],b[i]);
        return 1;
    }
    return 0;
}
static void tick(unsigned keys) {
    advance(&reference,keys);
    advance(&candidate,keys);
    if (!game) return; /* The version on the title screen differs. */
    ++refresh;
    if (cockpit) {
        // Same ROM, same inputs, only the view selector may differ.
        // Each camera must preserve the state of all twenty cars.
        for (int i=0;i<338;i++) {
            if (i==25 || (i==41 && m68k_read_memory_16(candidate.state+4)==2)) {
                assert(reference.mem[reference.state+i]==0);
                assert(candidate.mem[candidate.state+i]==2);
            } else if (reference.mem[reference.state+i]!=candidate.mem[candidate.state+i]) {
                fprintf(stderr,"Camera mismatch: frame %d, state byte %d\n",refresh,i);
                exit(1);
            }
        }
        return;
    }
    int state=memcmp(reference.mem+reference.state,candidate.mem+candidate.state,338);
    // 0.8.12 -> 0.8.13 only. The dedicated solo RPM bar changed.
    // These ten FIX cells are write-only. Compare everything else as usual.
    if (solo_tachometer) {
        for (int col=12;col<22;col++) {
            int cell=0x7002+32*col;
            reference.vram[cell]=candidate.vram[cell];
        }
    }
    int video=video_diff();
    int palette=memcmp(reference.mem+0x400000,candidate.mem+0x400000,8192);
    if (state || video || palette) {
        fprintf(stderr,"Mismatch at %d, state=%d VRAM=%d palette=%d\n",refresh,state,video,palette);
        exit(1);
    }
}
static void press(unsigned k) { tick(k); tick(0); }
static int bot(int i,int center) {
    short x=m68k_read_memory_16(bus->state+18+16*i);
    return 16|(x>center+7?4:x<center-7?8:0);
}
int main(int argc,char **argv) {
    assert(argc==15 || argc==17);
    if(argc==17) for(int i=0;i<2;i++) {
        FILE *f=fopen(argv[15+i],"rb");
        assert(f);
        fseek(f,0,SEEK_END);
        sizes[i]=ftell(f);
        rewind(f);
        planes[i]=malloc(sizes[i]);
        assert(planes[i] && fread(planes[i],1,sizes[i],f)==sizes[i]);
        fclose(f);
    }
    load(&reference,argv+1);
    load(&candidate,argv+7);
    int duo=atoi(argv[13]), course=atoi(argv[14]);
    solo_tachometer=!duo && getenv("LOTUS_COMPARE_0812")!=NULL;
    if (duo) press(32);
    for (int i=0;i<course;i++) press(8);
    check_motion=getenv("LOTUS_CHECK_MOTION")!=NULL;
    if(check_motion){
        fleet=atoi(getenv("LOTUS_FLEET_ADDR"));
        period=atoi(getenv("LOTUS_PERIOD_ADDR"));
    }
    game=1;
    press(16);
    assert(m68k_read_memory_16(bus->state)==1);
    assert(m68k_read_memory_16(bus->state+2)==course);
    assert(m68k_read_memory_16(bus->state+4)==1+duo);
    cockpit=getenv("LOTUS_COMPARE_COCKPIT")!=NULL;
    if (cockpit) {
        assert(bus==&candidate);
        m68k_write_memory_16(candidate.state+24,2);
        if (duo) m68k_write_memory_16(candidate.state+40,2);
    } else {
        for (int i=0;i<3;i++) press(duo?0x4040:64);
    }
    for (int i=0;i<150;i++) tick(duo?0x1010:16);
    for (int k=0;k<26000;k++) {
        int a=bot(0,duo?-44:-5), b=duo?bot(1,44):0;
        if (!cockpit && k%340==300) a|=64;
        if (!cockpit && duo && k%302==290) b|=64;
        if (k>=220 && k<241) a=32;
        if (k>=370 && k<390) a=24;
        if (k>=390 && k<410) a=20;
        tick(a|(b<<8));
        if (m68k_read_memory_16(bus->state+30) && (!duo || m68k_read_memory_16(bus->state+46))) {
            tick(0);
            tick(0);
            assert(reference.frames==candidate.frames && candidate.frames>0);
            printf("%d,%d,%d,%u,%llu,%llu,%u,%u,%u,%u\n",course+1,duo+1,refresh,
                   candidate.frames,reference.cycles,candidate.cycles,
                   reference.peak,candidate.peak,reference.late,candidate.late);
            return 0;
        }
    }
    return 2;
}
