//! Reads the raw knob values: an analog mux feeding an ADC.

#![no_std]

use embassy_time::Timer;
use esp_hal::{
    Async,
    gpio::{Level, Output, OutputConfig},
    peripherals::{GPIO3, GPIO4, GPIO7, GPIO10, GPIO20, GPIO21, SPI2},
    spi::{
        Mode,
        master::{Config, Spi},
    },
    time::Rate,
};
use knobs_common::KNOBS;

/// The mux channel each knob is wired to, RV1 first.
const CHANNELS: [u8; KNOBS] = [3, 0, 7, 5, 1, 2, 6, 4];

pub struct Pins {
    pub mux: (GPIO10<'static>, GPIO20<'static>, GPIO21<'static>),
    pub adc_clk: GPIO4<'static>,
    pub adc_do: GPIO3<'static>,
    pub adc_cs: GPIO7<'static>,
}

/// Collects the board's pins from the peripherals.
#[macro_export]
macro_rules! pins {
    ($p:ident) => {
        $crate::Pins {
            mux: ($p.GPIO10, $p.GPIO20, $p.GPIO21),
            adc_clk: $p.GPIO4,
            adc_do: $p.GPIO3,
            adc_cs: $p.GPIO7,
        }
    };
}

pub struct Knobs {
    /// The mux's address lines, lowest bit first.
    address: [Output<'static>; 3],
    adc: Spi<'static, Async>,
}

impl Knobs {
    pub fn new(spi: SPI2<'static>, pins: Pins) -> Self {
        let output = OutputConfig::default();
        let (a, b, c) = pins.mux;
        let address = [
            Output::new(a, Level::Low, output),
            Output::new(b, Level::Low, output),
            Output::new(c, Level::Low, output),
        ];
        // The ADC0831 accepts 10 to 400 kHz. It changes its output after each falling edge, so
        // mode 0 gives it half a clock to settle.
        let config = Config::default()
            .with_frequency(Rate::from_khz(200))
            .with_mode(Mode::_0);
        let adc = Spi::new(spi, config)
            .unwrap()
            .with_sck(pins.adc_clk)
            .with_miso(pins.adc_do)
            .with_cs(pins.adc_cs)
            .into_async();
        Self { address, adc }
    }

    /// Reads every knob once, which takes a little under 1 ms.
    pub async fn read(&mut self) -> [u8; KNOBS] {
        let mut readings = [0; KNOBS];
        for (reading, channel) in readings.iter_mut().zip(CHANNELS) {
            for (bit, pin) in self.address.iter_mut().enumerate() {
                pin.set_level((channel >> bit & 1 != 0).into());
            }
            Timer::after_micros(10).await;
            *reading = self.convert().await;
        }
        readings
    }

    async fn convert(&mut self) -> u8 {
        // One undefined bit, a leading zero, the 8 data bits, then 6 bits we don't need.
        let mut bits = [0; 2];
        self.adc.transfer_in_place_async(&mut bits).await.unwrap();
        (u16::from_be_bytes(bits) >> 6) as u8
    }
}
