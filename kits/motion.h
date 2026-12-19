// Educational dual-wheel controller, one 50 ms tick. Units: mm, ms, permille.
// This header owns no IO. Start at zero, require release then fresh hold.
#ifndef LH_MOTION_H
#define LH_MOTION_H
typedef struct {
    int black[2], white[2], mm_per_rev[2], ticks_per_rev[2];
} Calibration;
typedef struct {
    int adc[2], ticks[2], period_ms, age_ms, stop, held, calibrated;
} Frame;
typedef struct {
    int armed, prev, integral[2], silent[2], duty[2], target[2], speed[2];
} Drive;
enum Reason {READY, RUNNING, INVALID, LINE_LOST, STOP, FEEDBACK, TIMEOUT};
static inline int inhibit(Drive *d, int held, int why) {
    *d=(Drive){.prev=!!held};
    return why;
}
static inline int tick(Drive *d, const Calibration *cal, Frame f) {
    if (f.stop) return inhibit(d,f.held,STOP);
    if (f.age_ms<0 || f.age_ms>60 || f.period_ms<45 || f.period_ms>55)
        return inhibit(d,f.held,TIMEOUT);
    if (!f.calibrated) return inhibit(d,f.held,INVALID);
    int level[2];
    for(int i=0;i<2;i++){
        int x=f.adc[i], b=cal->black[i], w=cal->white[i];
        if (b<0 || b>4095 || w<0 || w>4095 || (b-w<400 && b-w> -400) ||
            x<0 || x>4095 || cal->ticks_per_rev[i]<100 || cal->ticks_per_rev[i]>10000 ||
            cal->mm_per_rev[i]<50 || cal->mm_per_rev[i]>500)
            return inhibit(d,f.held,INVALID);
        level[i]=(x-w)*1000/(b-w);
        if (level[i]< -100 || level[i]>1100) return inhibit(d,f.held,INVALID);
    }
    int sum=level[0]+level[1];
    if(sum<250 || sum>1750) return inhibit(d,f.held,LINE_LOST);
    if(!f.held) return inhibit(d,0,READY);
    if(!d->prev) d->armed=1;
    d->prev=1;
    if(!d->armed) return inhibit(d,1,READY);
    int turn=(level[0]-level[1])*30/1000;
    for(int i=0;i<2;i++){
        if(f.ticks[i]<0 || f.ticks[i]>500) return inhibit(d,1,FEEDBACK);
        int speed=f.ticks[i]*cal->mm_per_rev[i]*1000/(cal->ticks_per_rev[i]*f.period_ms);
        if(speed>180) return inhibit(d,1,FEEDBACK);
        d->silent[i]=(d->duty[i]>0 && !f.ticks[i])? d->silent[i]+1:0;
        if(d->silent[i]>=3) return inhibit(d,1,FEEDBACK);
        d->target[i]=60+(i?turn:-turn);
        d->speed[i]=speed;
        // A zero count may be missing feedback. Freeze the integrator and never
        // increase the request during the two ambiguous windows before lockout.
        if (d->silent[i]) continue;
        int err=d->target[i]-speed;
        int integral=d->integral[i]+err*f.period_ms;
        int u=err*2+integral/1000;
        if(u>=0 && u<=300) d->integral[i]=integral;
        d->duty[i]=u<0?0:(u>300?300:u);
    }
    return RUNNING;
}
#endif
