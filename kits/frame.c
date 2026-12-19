// Host-only. Reproduce one isolated frame in the course's motion.h controller.
#include "motion.h"
#include <stdio.h>
int main(void) {
    const Calibration c = {{3000,3000},{1000,1000},{180,180},{600,600}};
    const int adc[]={1000,1400,2000,2600,3000}, counts[]={0,5,10,15};
    for(int l=0;l<5;l++)for(int r=0;r<5;r++)
    for(int a=0;a<4;a++)for(int b=0;b<4;b++)
    for(int mode=0;mode<4;mode++){
        Drive d={0};
        Frame f={{adc[l],adc[r]},{counts[a],counts[b]},50,mode==1?61:0,mode==2,1,1};
        if(mode==3) d.prev=1; // already held during startup, no new edge
        int why=tick(&d,&c,f);
        printf("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n",
               l,r,a,b,mode,why,d.target[0],d.target[1],d.duty[0],d.duty[1],d.armed);
    }
}
