// Pico sensor bench. Observe requested duty over USB. NO motor outputs.
// GP6..GP9 must stay physically disconnected from any driver for this lab.
#include <stdio.h>
#include "pico/stdlib.h"
#include "hardware/adc.h"
#include "hardware/sync.h"
#include "motion.h"
#ifdef LH_LOGIC_PROBE
#include "outputs.h"
#endif
static volatile int edges[2];
static void rise(uint gpio, uint32_t events) {
    (void)events;
    unsigned i=gpio==10?0:1;
    int dir=gpio_get(i?13:11)?-1:1;
    if(edges[i]>=-500 && edges[i]<=500) edges[i]+=dir;
}
int main(void) {
    stdio_init_all();
    adc_init();
    adc_gpio_init(26); adc_gpio_init(27);
    for(uint i=10;i<=14;i++){gpio_init(i);gpio_set_dir(i,GPIO_IN);}
    gpio_pull_up(14);
    gpio_init(16);gpio_set_dir(16,GPIO_IN);gpio_pull_up(16);
    gpio_set_irq_enabled_with_callback(10,GPIO_IRQ_EDGE_RISE,true,rise);
    gpio_set_irq_enabled(12,GPIO_IRQ_EDGE_RISE,true);
    // Replace ALL calibration fields with measurements. Code counts A rising only.
    const Calibration cal={{3000,3000},{1000,1000},{180,180},{600,600}};
    const int calibrated=0;
    Drive d={.prev=1};
#ifdef LH_LOGIC_PROBE
    outputs_init();
#endif
    uint64_t prev=time_us_64(), deadline=prev+50000;
    while(true) {
        sleep_until(from_us_since_boot(deadline));
        uint64_t now=time_us_64();
        Frame f={.period_ms=(int)((now-prev)/1000),.calibrated=calibrated,
                 .held=!gpio_get(14),.stop=gpio_get(16)};
        prev=now; deadline=now+50000;
        uint32_t flags=save_and_disable_interrupts();
        for(int i=0;i<2;i++){f.ticks[i]=edges[i];edges[i]=0;}
        restore_interrupts(flags);
        for(int i=0;i<2;i++){adc_select_input(i);(void)adc_read();f.adc[i]=adc_read();}
        f.age_ms=(int)((time_us_64()-now)/1000);
        int state=tick(&d,&cal,f);
#ifdef LH_LOGIC_PROBE
        outputs_commit(state,&d);
#else
        printf("%llu,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n",
              (unsigned long long)now,f.adc[0],f.adc[1],f.ticks[0],f.ticks[1],
              d.speed[0],d.speed[1],d.duty[0],d.duty[1],state,f.period_ms);
#endif
    }
}
