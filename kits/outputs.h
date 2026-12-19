// For oscilloscope/logic analyser validation on an original Pico with no motor power.
// GP6/7 share a PWM slice; GP8/9 share another. Forward/coast only.
#ifndef LH_OUTPUTS_H
#define LH_OUTPUTS_H
#include "hardware/pwm.h"
#include "hardware/watchdog.h"
static void outputs_init(void) {
    for (uint pin=6;pin<=8;pin+=2) {
        uint s=pwm_gpio_to_slice_num(pin);
        pwm_config cfg=pwm_get_default_config();
        pwm_config_set_wrap(&cfg,999);
        pwm_config_set_clkdiv(&cfg,10.0f);
        pwm_init(s,&cfg,false);
        pwm_set_both_levels(s,0,0);
        gpio_set_function(pin,GPIO_FUNC_PWM);
        gpio_set_function(pin+1,GPIO_FUNC_PWM);
        pwm_set_enabled(s,true);
    }
    watchdog_enable(100,false);
}
static void outputs_commit(int mode, const Drive *d) {
    int ok=mode==RUNNING && !gpio_get(14) && !gpio_get(16);
    for (unsigned i=0; i<2; i++) {
        int u=d->duty[i];
        pwm_set_both_levels(pwm_gpio_to_slice_num(6+2*i),
                            ok && u>0 && u<=300 ? u:0,0);
    }
    watchdog_update();
}
#endif
