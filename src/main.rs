#![no_std]
#![no_main]

// use core::future::pending;
use embassy_executor::Spawner;
use embassy_time::Timer;
use panic_probe as _;

use crate::robert::Robert;

mod drivers;
mod robert;
mod usb_logger;
mod utils;

#[embassy_executor::main(
    executor = "embassy_rp::executor::Executor",
    entry = "cortex_m_rt::entry"
)]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    let mut robert = Robert::new(p, spawner);

    robert.led.set_color(128, 128, 0).unwrap();
    robert.buzzer.freq(1000).unwrap();

    loop {
        log::info!("Hello, World!\n");
        Timer::after_secs(1).await;
        robert.buzzer.silence();
    }

    // pending::<()>().await;
}
