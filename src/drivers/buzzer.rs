use embassy_rp::{
    Peri,
    pwm::{ChannelBPin, Config, Pwm, Slice},
};

use crate::utils::pwm_utils::{self, FreqError};

pub struct Buzzer<'a> {
    pwm: Pwm<'a>,
}

impl<'a> Buzzer<'a> {
    pub fn new<T: Slice>(slice: Peri<'a, T>, pin: Peri<'a, impl ChannelBPin<T>>) -> Self {
        let pwm = Pwm::new_output_b(slice, pin, Config::default());
        Self { pwm }
    }

    pub fn freq(&mut self, freq_hz: u32) -> Result<(), FreqError> {
        let mut cfg = pwm_utils::config_freq(freq_hz)?;
        cfg.compare_b = cfg.top / 2;
        self.pwm.set_config(&cfg);
        Ok(())
    }

    pub fn silence(&mut self) {
        self.pwm.set_config(&Config::default());
    }
}
