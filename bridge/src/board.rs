//! Finds the board's serial port and reads knob positions from it.

use std::{
    collections::HashMap,
    io::{self, ErrorKind, Read},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail};
use knobs_common::{Positions, frame::Decoder};
use serialport::{SerialPortType, TTYPort};

/// The USB ID of the ESP32-C3's built-in serial port. Every board with one of these chips has it.
const USB_ID: (u16, u16) = (0x303A, 0x1001);

/// How long to wait for bytes. Also limits how long a newly connected program waits for its
/// initial positions.
const READ_TIMEOUT: Duration = Duration::from_millis(20);

/// The board sends at least every 100 ms.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(2);

/// While no one reads the port, the board holds on to a few old frames. Skip whatever arrives
/// this soon after opening it.
const STALE_TIME: Duration = Duration::from_millis(150);

/// How many frames in a row prove that this is a knob board.
const PROOF_FRAMES: usize = 3;

/// How long to leave a port alone when it can't be opened, for example while flashing.
const RETRY_BUSY: Duration = Duration::from_secs(2);

/// How long to leave a port alone when something else is on it.
const RETRY_OTHER: Duration = Duration::from_secs(30);

pub struct Board {
    port: TTYPort,
    decoder: Decoder,
    last_frame: Instant,
}

impl Board {
    fn open(path: &str) -> serialport::Result<Self> {
        // USB ignores the baud rate.
        let port = serialport::new(path, 115_200)
            .timeout(READ_TIMEOUT)
            .open_native()?;
        Ok(Self {
            port,
            decoder: Decoder::default(),
            last_frame: Instant::now(),
        })
    }

    /// Makes sure that this is a knob board, and gets rid of old frames.
    fn verify(&mut self) -> Result<()> {
        let opened = Instant::now();
        while opened.elapsed() < STALE_TIME {
            self.read()?;
        }
        self.decoder = Decoder::default();
        while self.decoder.clean_frames() < PROOF_FRAMES {
            self.read()?;
            if opened.elapsed() > SILENCE_TIMEOUT {
                bail!("no knob data");
            }
        }
        Ok(())
    }

    /// Returns the newest positions, or `None` if none arrived in time.
    pub fn read(&mut self) -> io::Result<Option<Positions>> {
        let mut buffer = [0; 256];
        let count = match self.port.read(&mut buffer) {
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(count) => count,
            Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::Interrupted) => 0,
            Err(e) => return Err(e),
        };
        let positions = buffer[..count]
            .iter()
            .filter_map(|&byte| self.decoder.push(byte))
            .last();
        if positions.is_some() {
            self.last_frame = Instant::now();
        } else if self.last_frame.elapsed() > SILENCE_TIMEOUT {
            return Err(io::Error::new(ErrorKind::TimedOut, "no knob data"));
        }
        Ok(positions)
    }
}

pub struct Finder {
    port: Option<String>,
    /// Ports that didn't work, and when to try them again.
    skip: HashMap<String, Instant>,
}

impl Finder {
    pub fn new(port: Option<String>) -> Self {
        Self {
            port,
            skip: HashMap::new(),
        }
    }

    pub fn find(&mut self) -> Option<(String, Board)> {
        let ports = self.candidates();
        self.skip.retain(|port, _| ports.contains(port));
        for port in ports {
            let previous = self.skip.get(&port);
            if previous.is_some_and(|&retry| Instant::now() < retry) {
                continue;
            }
            let (error, delay) = match Board::open(&port).context("can't open it") {
                Ok(mut board) => match board.verify() {
                    Ok(()) => {
                        self.skip.remove(&port);
                        return Some((port, board));
                    }
                    Err(e) => (e, RETRY_OTHER),
                },
                Err(e) => (e, RETRY_BUSY),
            };
            if previous.is_none() {
                eprintln!("skipping {port} for now: {error:#}");
            }
            self.skip.insert(port, Instant::now() + delay);
        }
        None
    }

    fn candidates(&self) -> Vec<String> {
        if let Some(port) = &self.port {
            return vec![port.clone()];
        }
        serialport::available_ports()
            .unwrap_or_default()
            .into_iter()
            .filter(|port| match &port.port_type {
                SerialPortType::UsbPort(usb) => (usb.vid, usb.pid) == USB_ID,
                _ => false,
            })
            .map(|port| port.port_name)
            .collect()
    }
}
