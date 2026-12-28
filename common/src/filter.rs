//! Turns noisy 8-bit ADC readings into steady 0 to 127 positions.

/// Readings are smoothed in units of 1/64 of an ADC step.
const ONE: i32 = 64;

/// Each reading moves the smoothed value 1/8 of the way there: about 16 ms at 500 readings/s.
const SMOOTHING: i32 = 8;

/// Readings this close to either end count as the end, so that 0 and 127 can always be reached.
const END_MARGIN: i32 = 2 * ONE;

/// Smoothed units per position.
const STEP: i32 = 2 * ONE;

/// How far past a position's edge the knob has to go before the position changes.
const HYSTERESIS: i32 = ONE * 3 / 4;

pub struct Filter {
    smoothed: i32,
    position: u8,
}

impl Filter {
    pub fn new(reading: u8) -> Self {
        let smoothed = reading as i32 * ONE;
        Self {
            smoothed,
            position: (stretch(smoothed) / STEP) as u8,
        }
    }

    pub fn update(&mut self, reading: u8) -> u8 {
        self.smoothed += (reading as i32 * ONE - self.smoothed) / SMOOTHING;
        let value = stretch(self.smoothed);
        let low = self.position as i32 * STEP;
        if value < low - HYSTERESIS || value >= low + STEP + HYSTERESIS {
            self.position = (value / STEP) as u8;
        }
        self.position
    }
}

/// Spreads the range between the end margins over every position.
fn stretch(smoothed: i32) -> i32 {
    let max = 255 * ONE - 2 * END_MARGIN;
    (smoothed - END_MARGIN).clamp(0, max) * (128 * STEP - 1) / max
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(filter: &mut Filter, reading: u8) -> u8 {
        (0..200).map(|_| filter.update(reading)).last().unwrap()
    }

    #[test]
    fn reaches_both_ends_from_anywhere() {
        // An ADC error of one step must not hide the ends.
        for start in 0..=255 {
            for (reading, position) in [(0, 0), (1, 0), (254, 127), (255, 127)] {
                assert_eq!(settle(&mut Filter::new(start), reading), position);
            }
        }
    }

    #[test]
    fn a_sweep_visits_every_position_in_order() {
        let mut filter = Filter::new(0);
        let mut previous = 0;
        let mut visited = 1;
        for reading in 0..=255 {
            for _ in 0..50 {
                let position = filter.update(reading);
                assert!(position == previous || position == previous + 1);
                visited += usize::from(position != previous);
                previous = position;
            }
        }
        assert_eq!(visited, 128);
    }

    #[test]
    fn a_still_knob_is_silent() {
        // The worst case: a reading that flickers between two steps, at every level.
        let mut random = 1u32;
        for level in 0..255 {
            let mut filter = Filter::new(level);
            let settled = settle(&mut filter, level);
            let mut changes = 0;
            let mut previous = settled;
            for _ in 0..5000 {
                random = random.wrapping_mul(1664525).wrapping_add(1013904223);
                let position = filter.update(level + (random >> 31) as u8);
                changes += u32::from(position != previous);
                previous = position;
            }
            assert!(changes <= 1, "level {level}: {changes} changes");
        }
    }
}
