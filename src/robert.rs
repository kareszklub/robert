use embassy_executor::Spawner;
use embassy_rp::{
    adc::{self, Adc, Channel as AdcChannel, Config as AdcConfig},
    bind_interrupts,
    gpio::{
        Input,
        Pull::{self},
    },
    pwm::{Pwm, PwmOutput},
};

use crate::{
    drivers::{buzzer::Buzzer, rgb_led::RgbLed},
    usb_logger,
    utils::pwm_utils::{self},
};

bind_interrupts!(struct Irqs { ADC_IRQ_FIFO => adc::InterruptHandler; });

pub struct Robert<'a> {
    pub button: Input<'a>,
    pub buzzer: Buzzer<'a>,
    pub led: RgbLed<PwmOutput<'a>, PwmOutput<'a>, PwmOutput<'a>>,
}

impl<'a> Robert<'a> {
    pub fn new(p: embassy_rp::Peripherals, spawner: Spawner) -> Self {
        usb_logger::spawn_logger_task(p.USB, spawner);

        let button = Input::new(p.PIN_0, Pull::Up);

        let buzzer = Buzzer::new(p.PWM_SLICE7, p.PIN_15);

        let cfg = pwm_utils::config_freq(2000).unwrap();
        let (r, _) = Pwm::new_output_a(p.PWM_SLICE1, p.PIN_18, cfg.clone()).split();
        let (g, b) = Pwm::new_output_ab(p.PWM_SLICE0, p.PIN_16, p.PIN_17, cfg).split();
        let led = RgbLed::new(r.unwrap(), g.unwrap(), b.unwrap(), true).unwrap();

        let adc = Adc::new(p.ADC, Irqs, AdcConfig::default());

        Self {
            button,
            buzzer,
            led,
        }
    }

    pub async fn read_temp(&mut self) -> Result<f32, adc::Error> {
        let v = self.adc.read(&mut self.temp_sensor).await?;
        let t = 27.0 - (v as f32 - 0.706) / 0.001721;
        Ok(t)
    }
}
