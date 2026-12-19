// Desktop experiment only. No device, SDK or motor IO.
#include "motion.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>

enum Fault { NONE, LOST, STALE, OPEN, STOP_BUTTON };
static const Calibration cal={{3000,3000},{1000,1000},{180,180},{600,600}};
static double line(double x) {
#ifdef LH_HOLDOUT
    return -11*sin(x/72) + 4*sin(x/43);
#else
    return 16*sin(x/100);
#endif
}

// Coordinates in mm. Axle centre is (x,y); left is positive y.
static double run(enum Fault fault, int mirror, int report) {
    Drive d={.prev=1};
    double x=0,y=0,yaw=0,step=.05,peak=0,at_cut=0,tail=0;
    double v[2]={0}, fraction[2]={0};
    int locked=-1;
    for(int k=0;k<=240;k++){
        Frame f={.period_ms=50,.held=k!=0,.calibrated=1};
        for(int j=0;j<2;j++){
            double dy=j?-8.5:8.5;
            double sx=x+40*cos(yaw)-dy*sin(yaw);
            double sy=y+40*sin(yaw)+dy*cos(yaw);
            double dist=sy-mirror*line(sx);
            f.adc[j]=1000+(int)lround(2000*exp(-dist*dist/200));
            // Carry fractional encoder counts into the next observation window.
            fraction[j]+=v[j]*step*cal.ticks_per_rev[j]/cal.mm_per_rev[j];
            f.ticks[j]=(int)fraction[j];
            fraction[j]-=f.ticks[j];
        }
        if(k>=100 && k<110) {
            if(fault==LOST) f.adc[0]=f.adc[1]=1000;
            if(fault==STALE) f.age_ms=61;
            if(fault==OPEN) f.ticks[0]=0;
            if(fault==STOP_BUTTON) f.stop=1;
        }
        int state=tick(&d,&cal,f);
        double error=y-mirror*line(x);
        if(report) printf("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%.3f,%.3f,%.3f,%.3f,%.3f\n",
            k*50,f.adc[0],f.adc[1],f.ticks[0],f.ticks[1],d.target[0],d.target[1],
            d.duty[0],d.duty[1],state,v[0],v[1],x,y,error);
        if(k>0 && (k<100 || fault==NONE)) assert(state==RUNNING);
        if(k>=100 && state!=RUNNING && locked<0){
            locked=k;
            at_cut=x;
        }
        if(locked>=0) {
            assert(!d.armed && d.duty[0]==0 && d.duty[1]==0);
            tail=x-at_cut;
        }
        peak=fmax(peak,fabs(error));
        if(k==240)break;
        // Simplified lag with identical motors. One permille asks for 0.5 mm/s.
        for(int j=0;j<2;j++) v[j]+=.35*(.5*d.duty[j]-v[j]);
        double ds=.5*(v[1]+v[0])*step, da=(v[1]-v[0])*step/120;
        x+=ds*cos(yaw+.5*da);
        y+=ds*sin(yaw+.5*da);
        yaw+=da;
    }
    if(fault==NONE) assert(locked<0 && x>400 && peak<20);
    else {
        assert(locked==(fault==OPEN?102:100));
        assert(tail>0 && v[0]<.01 && v[1]<.01);
    }
    fprintf(stderr,"case=%d mirror=%d lock_ms=%d x_mm=%.2f max_abs_y_error_mm=%.2f coast_dx_mm=%.2f\n",
            fault,mirror,locked<0?-1:locked*50,x,peak,tail);
    return peak;
}
int main(int argc, char **argv) {
    int which=argc>1?atoi(argv[1]):0;
    if(which<0 || which>4) return 1;
    puts("ms,adcL,adcR,ticksL,ticksR,targetL,targetR,permilleL,permilleR,state,vL_mm_s,vR_mm_s,x_mm,y_mm,error_mm");
    double peak=run(NONE,1,which==0);
    double other=run(NONE,-1,0);
    assert(fabs(peak-other)<.001);
    for(int i=1;i<=4;i++) run((enum Fault)i,1,which==i);
    return 0;
}
