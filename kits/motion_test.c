#include "motion.h"
#include <assert.h>
#include <stdio.h>
int main(void) {
    Calibration cal={{3000,3000},{1000,1000},{180,180},{600,600}};
    Frame f={{2600,1400},{0,0},50,0,0,0,1};
    Drive d={.prev=1}; // boot while held cannot arm
    f.held=1;
    assert(tick(&d,&cal,f)==READY && !d.armed);
    f.held=0; assert(tick(&d,&cal,f)==READY);
    f.held=1; assert(tick(&d,&cal,f)==RUNNING);
    assert(d.target[0]==42 && d.target[1]==78 && d.duty[0]<d.duty[1]);
    f.ticks[0]=f.ticks[1]=5;
    assert(tick(&d,&cal,f)==RUNNING && d.speed[0]==30);
    for(int j=0;j<8;j++){
        Frame fault=f;
        switch(j){
            case 0: fault.age_ms=61;break;
            case 1: fault.adc[0]=fault.adc[1]=1000;break;
            case 2: fault.adc[0]=fault.adc[1]=3000;break;
            case 3: fault.ticks[0]=-1;break;
            case 4: fault.period_ms=100;break;
            case 5: fault.stop=1;break;
            case 6: fault.calibrated=0;break;
            case 7: fault.ticks[1]=500;break;
        }
        assert(tick(&d,&cal,fault)!=RUNNING && !d.armed && !d.duty[0] && !d.duty[1]);
        assert(tick(&d,&cal,f)==READY && !d.armed);
        f.held=0; tick(&d,&cal,f); f.held=1;
        assert(tick(&d,&cal,f)==RUNNING);
    }
    f.ticks[0]=0;
    int before=d.duty[0], prior=d.integral[0];
    for(int i=0;i<2;i++) {
        assert(tick(&d,&cal,f)==RUNNING);
        assert(d.duty[0]==before && d.integral[0]==prior);
    }
    assert(tick(&d,&cal,f)==FEEDBACK);
    assert(!d.armed && !d.duty[1]);
    puts("PASS  direction, speed, inhibition, timeout, sensor loss, stall, re-arm");
}
