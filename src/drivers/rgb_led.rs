use embassy_rp::pwm::SetDutyCycle;

pub struct RgbLed<R, G, B> {
    r: R,
    g: G,
    b: B,
    invert: bool,
}

impl<E, R, G, B> RgbLed<R, G, B>
where
    R: SetDutyCycle<Error = E>,
    G: SetDutyCycle<Error = E>,
    B: SetDutyCycle<Error = E>,
{
    pub fn new(r: R, g: G, b: B, invert: bool) -> Result<Self, E> {
        let mut led = Self { r, g, b, invert };
        led.set_color(0, 0, 0)?;
        Ok(led)
    }

    pub fn set_color(&mut self, mut r: u8, mut g: u8, mut b: u8) -> Result<(), E> {
        if self.invert {
            r = 255 - r;
            g = 255 - g;
            b = 255 - b;
        }
        self.r.set_duty_cycle_fraction(r as u16, 255)?;
        self.g.set_duty_cycle_fraction(g as u16, 255)?;
        self.b.set_duty_cycle_fraction(b as u16, 255)?;
        Ok(())
    }
}
