#include "pin.h"
#include "pwm.h"
#include "rgb_led.h"
#include <cmath>
#include <cstdio>
#include <hardware/adc.h>
#include <pico/cyw43_arch.h>
#include <pico/stdlib.h>

#define IR_SENSOR_PIN 26
#define IR_SENSOR_ADC_CHAN 0
#define MUX_S0_PIN 19
#define MUX_S1_PIN 20
#define MUX_S2_PIN 21

#define BUTTON_PIN 0
#define ENC_LB 6
#define ENC_LA 7
#define ENC_RB 8
#define ENC_RA 9

const int p[] = {5, 3, 7, 0, 1, 6, 2, 4};
int min_value[] = {10000, 10000, 10000, 10000,
                   10000, 10000, 10000, 10000};
int max_value[] = {0, 0, 0, 0, 0, 0, 0, 0};

int main() {

    stdio_init_all();
    cyw43_arch_init();
    adc_init();

    // TODO: This class has been implemented for a 7-sensor
    // prototype, so this needs to be updated
    // TrackSensor track(IR_SENSOR_PIN, IR_SENSOR_ADC_CHAN,
    //                   MUX_S0_PIN, MUX_S1_PIN,
    //                   MUX_S2_PIN);
    Pin button(0, Pin::Direction::In, Pin::Pull::Up);
    Pwm buzzer(15, 440);
    // buzzer.duty_u16(0xffff / 2);
    RGBLed led(18, 16, 17);
    led.set_color(0, 255, 255);

    Pin s0(MUX_S0_PIN), s1(MUX_S1_PIN), s2(MUX_S2_PIN);
    adc_gpio_init(IR_SENSOR_PIN);
    adc_select_input(IR_SENSOR_ADC_CHAN);

    while (button.value()) { sleep_ms(1000); }
    led.set_color(0, 0, 0);

    for (int k = 0; k < 3000; k++) {
        adc_select_input(IR_SENSOR_ADC_CHAN);
        for (int j = 0; j < 8; j++) {
            int i = p[j];
            s0.value(i & 1);
            s1.value((i >> 1) & 1);
            s2.value((i >> 2) & 1);
            sleep_us(20);
            uint16_t value = adc_read();
            if (min_value[i] > value) {
                min_value[i] = value;
            }
            if (max_value[i] < value) {
                max_value[i] = value;
            }
        }
        sleep_ms(1);
    }
    led.set_color(255, 0, 0);

    while (true) {
        for (int j = 0; j < 8; j++) {
            int i = p[j];
            s0.value(i & 1);
            s1.value((i >> 1) & 1);
            s2.value((i >> 2) & 1);
            sleep_us(20);
            int x = (adc_read() - min_value[i]) * 1000 /
                    (max_value[i] - min_value[i]);
            if (x < 50) x = 0;
            printf("%4.0f ", (float)x);
        }
        printf("\n");
        sleep_ms(10);
    }
}
