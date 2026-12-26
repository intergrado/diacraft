//! One finger.

use std::time::Duration;

use egui::Pos2;

use super::super::{SLOP, TAP_TIME};

/// One finger.
#[derive(Clone, Copy, Debug)]
pub(super) struct Finger {
    pub(super) id: u64,
    pub(super) start: Pos2,
    pub(super) at: Pos2,
    since: Duration,
    /// It has gone more than [`SLOP`] points from where it came down.
    pub(super) moved: bool,
}

impl Finger {
    pub(super) fn new(id: u64, at: Pos2, now: Duration) -> Finger {
        Finger { id, start: at, at, since: now, moved: false }
    }

    pub(super) fn go(&mut self, at: Pos2) {
        self.at = at;
        self.moved |= (at - self.start).length() > SLOP;
    }

    /// Whether lifting it now would be a tap.
    pub(super) fn taps(&self, now: Duration) -> bool {
        self.tap_left(now).is_some()
    }

    /// How long lifting it stays a tap; `None` when it is none any more.
    pub(super) fn tap_left(&self, now: Duration) -> Option<Duration> {
        TAP_TIME.checked_sub(now.saturating_sub(self.since)).filter(|_| !self.moved)
    }
}
