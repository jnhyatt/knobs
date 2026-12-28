//! The serial format: a header byte, then one byte per knob.
//!
//! Positions are 0 to 127, so the header is the only byte with its top bit set and a reader can
//! start anywhere in the stream. There is no checksum because USB already has one.

use crate::{KNOBS, Positions};

pub const FRAME_LEN: usize = 1 + KNOBS;

const HEADER: u8 = 0xB5;

pub fn encode(positions: &Positions) -> [u8; FRAME_LEN] {
    let mut frame = [HEADER; FRAME_LEN];
    for (byte, position) in frame[1..].iter_mut().zip(positions) {
        *byte = position & 0x7F;
    }
    frame
}

#[derive(Default)]
pub struct Decoder {
    positions: Positions,
    /// How many positions of the current frame have arrived. `None` between frames.
    received: Option<usize>,
    clean_frames: usize,
}

impl Decoder {
    pub fn push(&mut self, byte: u8) -> Option<Positions> {
        match (byte, self.received) {
            (HEADER, received) => {
                if received.is_some() {
                    self.clean_frames = 0;
                }
                self.received = Some(0);
                None
            }
            (0..=0x7F, Some(n)) => {
                self.positions[n] = byte;
                if n + 1 < KNOBS {
                    self.received = Some(n + 1);
                    return None;
                }
                self.received = None;
                self.clean_frames += 1;
                Some(self.positions)
            }
            _ => {
                self.received = None;
                self.clean_frames = 0;
                None
            }
        }
    }

    /// How many frames have arrived back to back, with nothing else in between. Tells a knob board
    /// apart from some other device that happens to send a header byte.
    pub fn clean_frames(&self) -> usize {
        self.clean_frames
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::vec::Vec;

    const A: Positions = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 126, 127];
    const B: Positions = [127; KNOBS];

    fn decode(bytes: &[u8]) -> (Vec<Positions>, usize) {
        let mut decoder = Decoder::default();
        let frames = bytes.iter().filter_map(|&b| decoder.push(b)).collect();
        (frames, decoder.clean_frames())
    }

    #[test]
    fn round_trip() {
        let bytes = [encode(&A), encode(&B)].concat();
        assert_eq!(decode(&bytes), ([A, B].into(), 2));
    }

    #[test]
    fn joins_at_any_byte() {
        let bytes = [encode(&A), encode(&B)].concat();
        for start in 1..=FRAME_LEN {
            assert_eq!(decode(&bytes[start..]), ([B].into(), 1), "start {start}");
        }
    }

    #[test]
    fn survives_a_reset_mid_frame() {
        let frame = encode(&A);
        for cut in 1..FRAME_LEN {
            let bytes = [&frame[..cut], b"ESP-ROM:esp32c3\r\n", &encode(&B)].concat();
            // The boot text can complete the cut frame, but never damages the next one.
            assert_eq!(decode(&bytes).0.last(), Some(&B), "cut {cut}");
            assert_eq!(decode(&bytes).1, 1, "cut {cut}");
        }
    }

    #[test]
    fn missing_bytes_drop_only_that_frame() {
        let bytes = [&encode(&A)[..5], &encode(&B)[..]].concat();
        assert_eq!(decode(&bytes), ([B].into(), 1));
    }
}
