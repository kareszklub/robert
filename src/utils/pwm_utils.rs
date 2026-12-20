use embassy_rp::{clocks, pwm::Config};
use fixed::{FixedU16, types::extra::U4};

#[derive(Debug)]
pub enum FreqError {
    Zero,
    TooSlow,
    TooFast,
}

pub fn config_freq(freq_hz: u32) -> Result<Config, FreqError> {
    if freq_hz == 0 {
        return Err(FreqError::Zero);
    }

    let clk_hz = clocks::clk_sys_freq();

    let ticks16 = clk_hz as u64 * 16 / freq_hz as u64;
    let div16 = ticks16.div_ceil(65_536).max(16);
    if div16 > 255 * 16 + 15 {
        return Err(FreqError::TooSlow);
    }

    let top = (ticks16 + div16 / 2) / div16 - 1;
    if top == 0 {
        return Err(FreqError::TooFast);
    }

    let mut cfg = Config::default();
    cfg.divider = FixedU16::<U4>::from_bits(div16 as u16);
    cfg.top = top as u16;
    Ok(cfg)
}
