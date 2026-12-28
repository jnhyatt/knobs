//! The main firmware: sends knob positions over USB serial.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Ticker, with_timeout};
use esp_backtrace as _;
use esp_hal::{
    Async,
    timer::timg::TimerGroup,
    usb::usb_serial_jtag::{Config, UsbSerialJtag, UsbSerialJtagTx},
};
use firmware::Knobs;
use knobs_common::{Positions, filter::Filter, frame};

esp_bootloader_esp_idf::esp_app_desc!();

const SCAN_INTERVAL: Duration = Duration::from_millis(2);

/// How often to send when nothing changes, so that a new listener gets the positions right away.
const REPEAT_INTERVAL: Duration = Duration::from_millis(100);

/// Holds only the newest positions, so nothing piles up while no one is listening.
static POSITIONS: Signal<CriticalSectionRawMutex, Positions> = Signal::new();

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    let p = esp_hal::init(esp_hal::Config::default());
    esp_rtos::start(TimerGroup::new(p.TIMG0).timer0);

    let usb = UsbSerialJtag::new(p.USB_DEVICE, p.GPIO19, p.GPIO18, Config::default())
        .unwrap()
        .into_async();
    let (_, tx) = usb.split();
    spawner.spawn(send(tx).unwrap());

    let mut knobs = Knobs::new(p.SPI2, firmware::pins!(p));
    let mut filters = knobs.read().await.map(Filter::new);
    let mut previous = None;
    let mut ticker = Ticker::every(SCAN_INTERVAL);
    loop {
        let readings = knobs.read().await;
        let mut positions = Positions::default();
        for i in 0..positions.len() {
            positions[i] = filters[i].update(readings[i]);
        }
        if previous != Some(positions) {
            previous = Some(positions);
            POSITIONS.signal(positions);
        }
        ticker.next().await;
    }
}

#[embassy_executor::task]
async fn send(mut tx: UsbSerialJtagTx<'static, Async>) {
    let mut positions = POSITIONS.wait().await;
    loop {
        // These wait for as long as no program on the computer reads the port.
        let frame = frame::encode(&positions);
        let mut sent = 0;
        while sent < frame.len() {
            sent += tx.write_async(&frame[sent..]).await.unwrap();
        }
        tx.flush_async().await.unwrap();

        if let Ok(new) = with_timeout(REPEAT_INTERVAL, POSITIONS.wait()).await {
            positions = new;
        }
    }
}
