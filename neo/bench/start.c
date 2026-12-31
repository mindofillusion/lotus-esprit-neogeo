#include "libretro.h"
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <stdarg.h>
static void logger(enum retro_log_level l,const char *fmt,...){(void)l; va_list ap;va_start(ap,fmt);vfprintf(stderr,fmt,ap);va_end(ap);}
static const char *dir="variants"; static unsigned frame=0; static unsigned long nonzero=0; static enum retro_pixel_format fmt=RETRO_PIXEL_FORMAT_0RGB1555; static struct retro_keyboard_callback kb;
static bool env(unsigned cmd,void *data){fprintf(stderr,"ENV %u\n",cmd);
 if(cmd==RETRO_ENVIRONMENT_GET_LOG_INTERFACE){((struct retro_log_callback*)data)->log=logger;return true;}
 if(cmd==RETRO_ENVIRONMENT_GET_SYSTEM_DIRECTORY || cmd==RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY || cmd==RETRO_ENVIRONMENT_GET_CORE_ASSETS_DIRECTORY){*(const char**)data=dir;return true;}
 if(cmd==RETRO_ENVIRONMENT_SET_PIXEL_FORMAT){fmt=*(enum retro_pixel_format*)data;return true;}
 if(cmd==RETRO_ENVIRONMENT_SET_KEYBOARD_CALLBACK){kb=*(struct retro_keyboard_callback*)data;return true;}
 if(cmd==RETRO_ENVIRONMENT_GET_VARIABLE){struct retro_variable *v=data; if(!strcmp(v->key,"puae_kickstart")){v->value="auto";return true;} if(!strcmp(v->key,"puae_joyport")){v->value="joystick";return true;} if(!strcmp(v->key,"puae_joyport_order")){v->value="1234";return true;} if(!strcmp(v->key,"puae_retropad_options")){v->value="disabled";return true;} if(!strcmp(v->key,"puae_horizontal_pos")){v->value="-30";return true;} if(!strcmp(v->key,"puae_model")){v->value="A500";return true;} return false;}
 if(cmd==RETRO_ENVIRONMENT_GET_CAN_DUPE){*(bool*)data=true;return true;}
 if(cmd==RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE){*(bool*)data=false;return true;}
 if(cmd==RETRO_ENVIRONMENT_GET_LANGUAGE){*(unsigned*)data=0;return true;}
 return false;
}

static int boot,mode;
static FILE *pix;
static void video(const void *p,unsigned w,unsigned h,size_t pitch){
 if(!pix||!p||frame<13200||w!=720||h<228)return;
 uint16_t out[320*96];for(int y=0;y<96;y++)for(int x=0;x<320;x++)
 out[y*320+x]=((uint16_t*)((char*)p+(36+y*2)*pitch))[10+x*2];
 fwrite(out,2,320*96,pix);
}
static void sample(int16_t l,int16_t r){nonzero+=(l!=0||r!=0);} static size_t batch(const int16_t *d,size_t n){for(size_t i=0;i<n;i++)sample(d[2*i],d[2*i+1]);return n;}static void poll(void){} static int16_t input(unsigned p,unsigned d,unsigned i,unsigned k){(void)i; if(p>1||d!=RETRO_DEVICE_JOYPAD)return 0; if(k==RETRO_DEVICE_ID_JOYPAD_B){if((frame>=6800&&frame<6850)||(frame>=8000&&frame<8050)||(frame>=10000&&frame<10050)||(frame>=12000&&frame<12050)||(frame>=14000&&frame<14050))return 1;}
 if(frame<12900){
 if(p==0&&k==RETRO_DEVICE_ID_JOYPAD_DOWN&&frame>=8640&&frame<8820&&(frame-8640)%60<10)return 1;
 return p==0&&k==RETRO_DEVICE_ID_JOYPAD_RIGHT&&frame>=9160&&frame<9170;
 }
 int t=(int)frame-13231;
 if(mode && t>=0 && t<abs(mode) && k==(mode<0?RETRO_DEVICE_ID_JOYPAD_LEFT:RETRO_DEVICE_ID_JOYPAD_RIGHT))return 1;
 return k==RETRO_DEVICE_ID_JOYPAD_UP;}
int main(int argc,char **argv){if(argc<2)return 1;retro_set_environment(env);retro_set_video_refresh(video);retro_set_audio_sample(sample);retro_set_audio_sample_batch(batch);retro_set_input_state(input);retro_set_input_poll(poll);retro_init();struct retro_game_info g={argv[1],0,0,0};if(!retro_load_game(&g)){puts("load failed");return 2;}retro_set_controller_port_device(0,RETRO_DEVICE_JOYPAD);retro_set_controller_port_device(1,RETRO_DEVICE_JOYPAD);struct retro_system_av_info av;retro_get_system_av_info(&av);printf("fps %.6f hz %.2f\n",av.timing.fps,av.timing.sample_rate);for(frame=0;frame<23001;frame++){if(kb.callback&&(frame==400||frame==500||frame==600)){kb.callback(true,RETROK_RETURN,'\r',0);}if(kb.callback&&(frame==401||frame==501||frame==601)){kb.callback(false,RETROK_RETURN,'\r',0);}if(kb.callback&&(frame==7000||frame==9000||frame==11000)){kb.callback(true,RETROK_SPACE,' ',0);}if(kb.callback&&(frame==7001||frame==9001||frame==11001)){kb.callback(false,RETROK_SPACE,' ',0);}
if(frame==12800){
 size_t len=retro_serialize_size();void *buf=malloc(len);
 if(!retro_serialize(buf,len))return 3;
 FILE *f=fopen("snapshot","wb");fwrite(buf,len,1,f);fclose(f);break;}
 retro_run();}
retro_unload_game();retro_deinit();}
