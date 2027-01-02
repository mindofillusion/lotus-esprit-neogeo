// Feed a raw pair of joypads per race tick. All paths relative to the bench.
#define main legacy_start
#include "start.c"
#undef main
static int players;
static unsigned char pads[65536][2];
static FILE *movie;
static int16_t controls(unsigned p,unsigned d,unsigned i,unsigned k) {
    if (frame<12900) {
        if (players==1 || frame<8200 || frame>=9900) return input(p,d,i,k);
        if (p || d!=RETRO_DEVICE_JOYPAD) return 0;
        const unsigned down[]={8410,8580,8640,8830,8890,8950};
        for(int j=0;j<6;j++) if(frame-down[j]<10) return k==RETRO_DEVICE_ID_JOYPAD_DOWN;
        return k==RETRO_DEVICE_ID_JOYPAD_RIGHT && (frame-8500<10||frame-8730<10||frame-9090<10);
    }
    if (p>=players || d!=RETRO_DEVICE_JOYPAD) return 0;
    unsigned origin=players==1?13231:13234;
    int mask=pads[frame>origin?frame-origin:0][p];
    return !!(mask & (k==RETRO_DEVICE_ID_JOYPAD_UP?16:k==RETRO_DEVICE_ID_JOYPAD_DOWN?32:
                     k==RETRO_DEVICE_ID_JOYPAD_LEFT?4:k==RETRO_DEVICE_ID_JOYPAD_RIGHT?8:0));
}
static void capture(const void *p,unsigned w,unsigned h,size_t pitch) {
    if(!movie||frame<13200)return;
    if(!p||w!=720||h<452||fmt!=RETRO_PIXEL_FORMAT_RGB565)abort();
    uint16_t rgb[208][320];
    for(int y=0;y<208;y++)for(int x=0;x<320;x++)
        rgb[y][x]=((uint16_t*)((char*)p+(36+y*2)*pitch))[10+x*2];
    if(fwrite(rgb,sizeof rgb,1,movie)!=1)abort();
}
int main(int argc,char **argv) {
    if(argc<3 || (players=atoi(argv[2]))<1 || players>2) return 1;
    retro_set_environment(env); retro_set_video_refresh(capture); retro_set_audio_sample(sample);
    retro_set_audio_sample_batch(batch); retro_set_input_state(controls); retro_set_input_poll(poll);
    retro_init();
    struct retro_game_info g={argv[1],0,0,0};
    if(!retro_load_game(&g))return 2;
    for(int i=0;i<2;i++) retro_set_controller_port_device(i,RETRO_DEVICE_JOYPAD);
    const char *snap=players==1?"snapshot":"duosnap";
    size_t len=retro_serialize_size(); void *buf=malloc(len);
    if(argc==3){
        // Preserve the menu restore in the original two-controller capture.
        // On this PUAE build a direct cold boot starts the duo race three
        // refreshes earlier, even with otherwise identical settings.
        if(players==2){
            FILE *menu=fopen("selection","rb"); if(!menu)return 10;
            size_t used=fread(buf,1,len,menu); fclose(menu);
            retro_run();
            if(!retro_unserialize(buf,used))return 11;
        }
        for(frame=players==2?8200:0;frame<12800;frame++){
            if(frame==8200 && players==1){
                FILE *menu=fopen("selection","wb");
                if(!menu||!retro_serialize(buf,len)||fwrite(buf,len,1,menu)!=1)return 12;
                fclose(menu);
            }
            if(kb.callback){
                if(frame==400||frame==500||frame==600)kb.callback(true,RETROK_RETURN,'\r',0);
                if(frame==401||frame==501||frame==601)kb.callback(false,RETROK_RETURN,'\r',0);
                if(frame==7000||frame==9000||frame==11000)kb.callback(true,RETROK_SPACE,' ',0);
                if(frame==7001||frame==9001||frame==11001)kb.callback(false,RETROK_SPACE,' ',0);
            }
            retro_run();
        }
        FILE *f=fopen(snap,"wb");
        if(!f||!retro_serialize(buf,len)||fwrite(buf,len,1,f)!=1)return 3;
        fclose(f);
    }else{
        FILE *f=fopen(snap,"rb"); if(!f)return 4;
        len=fread(buf,1,len,f); fclose(f); retro_run(); if(!retro_unserialize(buf,len))return 5;
        char path[512];
        snprintf(path,sizeof path,"%s.pad",argv[3]); f=fopen(path,"rb"); if(!f)return 6;
        unsigned count=fread(pads,2,65536,f); fclose(f);if(count<2||count>65524)return 7;
        for(unsigned j=count;j<count+8;j++)memcpy(pads[j],pads[count-1],2);
        snprintf(path,sizeof path,"%s.a",argv[3]); f=fopen(path,"wb"); if(!f)return 8;
        if(argc>4){snprintf(path,sizeof path,"%s.565",argv[3]);movie=fopen(path,"wb");if(!movie)return 9;}
        for(frame=12800;frame<13230+count+8;frame++){
            retro_run();
            if(frame>=13200 && fwrite((unsigned char*)retro_get_memory_data(2)+0x7d18c,592,1,f)!=1)abort();
        }
        fclose(f);if(movie)fclose(movie);
    }
    free(buf); retro_unload_game();retro_deinit();
}
