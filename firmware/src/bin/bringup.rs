//! Prints the raw ADC readings as text, for checking a newly built board.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Instant};
use esp_backtrace as _;
use esp_hal::timer::timg::TimerGroup;
use esp_println::{print, println};
use firmware::Knobs;

esp_bootloader_esp_idf::esp_app_desc!();

const PRINT_INTERVAL: Duration = Duration::from_millis(500);

#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    let p = esp_hal::init(esp_hal::Config::default());
    esp_rtos::start(TimerGroup::new(p.TIMG0).timer0);

    let mut knobs = Knobs::new(p.SPI2, firmware::pins!(p));
    loop {
        let mut low = knobs.read().await;
        let mut high = low;
        let end = Instant::now() + PRINT_INTERVAL;
        while Instant::now() < end {
            let readings = knobs.read().await;
            for i in 0..readings.len() {
                low[i] = low[i].min(readings[i]);
                high[i] = high[i].max(readings[i]);
            }
        }

        // Laid out like the board. The spread is how much a reading moved since the last print.
        println!("reading (spread), 0-255");
        for i in 0..low.len() {
            print!("RV{:<2} {:>3} ({:>3})   ", i + 1, high[i], high[i] - low[i]);
            if i % 4 == 3 {
                println!();
            }
        }
        println!();
    }
}
