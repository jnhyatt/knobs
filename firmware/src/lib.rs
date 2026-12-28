//! Reads the raw knob values: two analog muxes feeding one ADC.

#![no_std]

use embassy_time::Timer;
use esp_hal::{
    Async,
    gpio::{Level, Output, OutputConfig},
    peripherals::{GPIO0, GPIO1, GPIO3, GPIO4, GPIO6, GPIO7, GPIO10, GPIO20, GPIO21, SPI2},
    spi::{
        Mode,
        master::{Config, Spi},
    },
    time::Rate,
};
use knobs_common::KNOBS;

/// The channel of U2 that U3 feeds.
const CASCADE: u8 = 7;

enum Input {
    U2(u8),
    U3(u8),
}

/// Where each knob is wired, RV1 first.
const INPUTS: [Input; KNOBS] = [
    Input::U2(1),
    Input::U2(5),
    Input::U3(5),
    Input::U2(4),
    Input::U2(2),
    Input::U2(0),
    Input::U3(3),
    Input::U3(4),
    Input::U2(6),
    Input::U2(3),
    Input::U3(7),
    Input::U3(6),
];

struct Mux([Output<'static>; 3]);

impl Mux {
    fn select(&mut self, channel: u8) {
        for (bit, pin) in self.0.iter_mut().enumerate() {
            pin.set_level((channel >> bit & 1 != 0).into());
        }
    }
}

pub struct Pins {
    pub u2: (GPIO10<'static>, GPIO21<'static>, GPIO7<'static>),
    pub u3: (GPIO1<'static>, GPIO0<'static>, GPIO4<'static>),
    pub adc_clk: GPIO6<'static>,
    pub adc_do: GPIO3<'static>,
    pub adc_cs: GPIO20<'static>,
}

/// Collects the board's pins from the peripherals.
#[macro_export]
macro_rules! pins {
    ($p:ident) => {
        $crate::Pins {
            u2: ($p.GPIO10, $p.GPIO21, $p.GPIO7),
            u3: ($p.GPIO1, $p.GPIO0, $p.GPIO4),
            adc_clk: $p.GPIO6,
            adc_do: $p.GPIO3,
            adc_cs: $p.GPIO20,
        }
    };
}

pub struct Knobs {
    u2: Mux,
    u3: Mux,
    adc: Spi<'static, Async>,
}

impl Knobs {
    pub fn new(spi: SPI2<'static>, pins: Pins) -> Self {
        let output = OutputConfig::default();
        let (a, b, c) = pins.u2;
        let u2 = Mux([
            Output::new(a, Level::Low, output),
            Output::new(b, Level::Low, output),
            Output::new(c, Level::Low, output),
        ]);
        let (a, b, c) = pins.u3;
        let u3 = Mux([
            Output::new(a, Level::Low, output),
            Output::new(b, Level::Low, output),
            Output::new(c, Level::Low, output),
        ]);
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
        Self { u2, u3, adc }
    }

    /// Reads every knob once, which takes a little over 1 ms.
    pub async fn read(&mut self) -> [u8; KNOBS] {
        let mut readings = [0; KNOBS];
        for (reading, input) in readings.iter_mut().zip(&INPUTS) {
            match *input {
                Input::U2(channel) => self.u2.select(channel),
                Input::U3(channel) => {
                    self.u3.select(channel);
                    self.u2.select(CASCADE);
                }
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
