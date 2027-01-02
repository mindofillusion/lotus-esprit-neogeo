// Observe all 20 cars between two complete frames, including the distant pack.
// The same linked program runs unmodified under Geolith for the movie.
#define main replay_cli
#include "replay.c"
#undef main
int main(int argc, char **argv){
    assert(argc==10);
    load(&candidate,argv+1);
    unsigned fleet=0x100000+atoi(argv[7]);
    int players=atoi(argv[8]);
    if(players==2){advance(&candidate,32);advance(&candidate,0);}
    FILE *f=fopen(argv[9],"rb");
    static unsigned char controls[65536][2];
    assert(f);
    int count=fread(controls,2,65536,f);
    fclose(f);
    assert(count>1);
    advance(&candidate,16);
    assert(m68k_read_memory_16(candidate.state+4)==players);
    int previous=-1;
    for(int frame=0;frame<count*2+500;frame++){
        int next=m68k_read_memory_16(candidate.state+6)-148;
        if(next<0)next=0;
        unsigned pad=controls[next][0]|(controls[next][1]<<8);
        advance(&candidate,pad);
        int t=m68k_read_memory_16(candidate.state+6)-149;
        if(t<=previous)continue;
        assert(t==previous+1);
        previous=t;
        printf("%d",t);
        for(int i=0;i<20;i++){
            unsigned p=fleet+14*i;
            printf(",%d,%d,%d",(int)m68k_read_memory_32(p),
                   (short)m68k_read_memory_16(p+12),m68k_read_memory_16(p+4));
        }
        puts("");
        if(t==count-1)return 0;
    }
    return 1;
}
