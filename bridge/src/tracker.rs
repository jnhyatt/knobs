//! Decides which knob positions need sending.

use knobs_common::Positions;

/// A knob's index and position.
pub type Change = (usize, u8);

pub struct Tracker {
    send_initial: bool,
    sent: Option<Positions>,
}

impl Tracker {
    pub fn new(send_initial: bool) -> Self {
        Self {
            send_initial,
            sent: None,
        }
    }

    pub fn board_connected(&mut self) {
        // Knobs may have moved while the board was away. Without initial positions, that has to
        // stay silent, so start over from wherever they are now.
        if !self.send_initial {
            self.sent = None;
        }
    }

    pub fn update(&mut self, positions: Positions) -> Vec<Change> {
        let changes = match self.sent {
            Some(sent) => changes(&positions).filter(|&(i, p)| sent[i] != p).collect(),
            None if self.send_initial => changes(&positions).collect(),
            None => Vec::new(),
        };
        self.sent = Some(positions);
        changes
    }

    /// What to send to a program that has just connected.
    pub fn initial_positions(&self) -> Vec<Change> {
        match &self.sent {
            Some(sent) if self.send_initial => changes(sent).collect(),
            _ => Vec::new(),
        }
    }
}

fn changes(positions: &Positions) -> impl Iterator<Item = Change> {
    positions.iter().copied().enumerate()
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: Positions = [5; 12];
    const MOVED: Positions = [5, 5, 9, 5, 5, 5, 5, 5, 5, 5, 5, 0];

    #[test]
    fn sends_everything_first_then_only_changes() {
        let mut tracker = Tracker::new(true);
        assert!(tracker.initial_positions().is_empty());
        tracker.board_connected();
        assert_eq!(tracker.update(START).len(), 12);
        assert_eq!(tracker.update(START), []);
        assert_eq!(tracker.update(MOVED), [(2, 9), (11, 0)]);
        assert_eq!(tracker.initial_positions().len(), 12);
        assert_eq!(tracker.initial_positions()[2], (2, 9));
    }

    #[test]
    fn catches_up_after_a_replug() {
        let mut tracker = Tracker::new(true);
        tracker.board_connected();
        tracker.update(START);
        tracker.board_connected();
        assert_eq!(tracker.update(MOVED), [(2, 9), (11, 0)]);
    }

    #[test]
    fn without_initial_positions_only_movement_is_sent() {
        let mut tracker = Tracker::new(false);
        tracker.board_connected();
        assert_eq!(tracker.update(START), []);
        assert_eq!(tracker.initial_positions(), []);
        assert_eq!(tracker.update(MOVED), [(2, 9), (11, 0)]);
        tracker.board_connected();
        assert_eq!(tracker.update(START), []);
    }
}
