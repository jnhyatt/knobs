//! Code shared by the firmware and the bridge, plus firmware logic that can be tested on a PC.

#![no_std]

pub mod filter;
pub mod frame;

pub const KNOBS: usize = 12;

/// Every knob's position, RV1 first, each 0 (counter-clockwise) to 127 (clockwise).
pub type Positions = [u8; KNOBS];
