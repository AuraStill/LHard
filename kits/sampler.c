// Original Raspberry Pi Pico (RP2040). Do not connect motors.
#include <stdio.h>
#include <inttypes.h>
#include "pico/stdlib.h"
#include "hardware/adc.h"

int main(void) {
    stdio_init_all();
    gpio_init(15);
    gpio_set_dir(15, GPIO_OUT);
    adc_init();
    adc_gpio_init(26);
    adc_select_input(0);
    for (uint32_t n = 0; ; n++) {
        uint64_t us = time_us_64();
        uint16_t code = adc_read();
        gpio_put(15, (n / 5) % 2);
        printf("%" PRIu32 ",%" PRIu64 ",%u\n", n, us, (unsigned)code);
        sleep_ms(100); // approximate, includes logging overhead
    }
}
