// Observe all 20 cars between two complete frames, including the distant pack.
// The same linked program runs unmodified under Geolith for the movie.
#define main replay_cli
#include "replay.c"
#undef main
int main(int argc, char **argv){
    assert(argc==9);
    load(&candidate,argv+1);
    unsigned fleet=0x100000+atoi(argv[7]);
    int turn=atoi(argv[8]);
    int previous=-1;
    for(int frame=0;frame<1100;frame++){
        int next=m68k_read_memory_16(candidate.state+6)-148;
        unsigned pad=16;
        if(next>=1 && next<=abs(turn))pad|=turn<0?4:8;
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
        if(t==656)return 0;
    }
    return 1;
}
