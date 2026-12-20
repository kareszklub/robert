#![no_std]
#![no_main]

// use core::future::pending;
use embassy_executor::Spawner;
use embassy_time::Timer;
use panic_probe as _;

mod usb_logger;

#[embassy_executor::main(
    executor = "embassy_rp::executor::Executor",
    entry = "cortex_m_rt::entry"
)]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    usb_logger::spawn_logger_task(p.USB, spawner);

    loop {
        log::info!("Hello, World!\n");
        Timer::after_secs(1).await;
    }

    // pending::<()>().await;
}
