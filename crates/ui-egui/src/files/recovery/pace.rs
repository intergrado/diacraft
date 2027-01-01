//! When the next recovery copy of a drawing in a page is made. The page has one thread, which makes the bytes between two frames, so a copy waits for a pause in the work and never takes more than
//! a small part of the time. Pure: the clock, the setting and the rest are given.

use std::time::Duration;

/// How much longer a copy that is due waits for a drag or a dialog to end.
const PATIENCE: Duration = Duration::from_secs(60);

/// Making copies takes at most one part in this many of the time.
const SHARE: u32 = 100;

/// What the next copy of a drawing waits for, on the window's clock.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pace {
    /// The time now.
    pub(super) now: Duration,
    /// When the copy is due by the person's interval.
    pub(super) due: Duration,
    /// Until when the window makes no copy, for what the last ones took ([`rest_after`]).
    pub(super) rest: Duration,
    /// A drag or a dialog is on, or a text box that only shows the words of a drawing.
    pub(super) busy: bool,
    /// The page is being hidden or left: nothing is waited for.
    pub(super) leaving: bool,
}

impl Pace {
    /// How long until the copy is made: none when it is made now.
    pub(super) fn wait(self) -> Option<Duration> {
        if self.leaving {
            return None;
        }
        let at = self.due.max(self.rest);
        let at = if self.busy { at.saturating_add(PATIENCE) } else { at };
        at.checked_sub(self.now).filter(|left| !left.is_zero())
    }
}

/// Until when no copy is made after one that took `cost` and ended at `ended`, where the window rested until `rest` before it.
pub(super) fn rest_after(rest: Duration, ended: Duration, cost: Duration) -> Duration {
    rest.max(ended).saturating_add(cost.saturating_mul(SHARE))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/pace/tests.rs"]
mod tests;
