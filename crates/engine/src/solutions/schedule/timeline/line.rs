//! A timeline's line and dates.

use crate::draw;

/// A timeline's line and dates.
#[derive(Clone, Copy, Debug)]
pub(super) struct Line {
    pub(super) id: u32,
    pub(super) begin: (f64, f64),
    pub(super) end: (f64, f64),
    pub(super) start: f64,
    pub(super) finish: f64,
}

impl Line {
    /// Where `p` falls along the line, from 0 at its begin to 1 at its end, and how far from it.
    pub(super) fn project(&self, p: (f64, f64)) -> (f64, f64) {
        let (dx, dy) = (self.end.0 - self.begin.0, self.end.1 - self.begin.1);
        let long = dx * dx + dy * dy;
        if long <= 0.0 {
            return (0.0, (p.0 - self.begin.0).hypot(p.1 - self.begin.1));
        }
        let f = ((p.0 - self.begin.0) * dx + (p.1 - self.begin.1) * dy) / long;
        let (fx, fy) = (self.begin.0 + f * dx, self.begin.1 + f * dy);
        (f, (p.0 - fx).hypot(p.1 - fy))
    }

    /// The point at the share `f` of the line.
    pub(super) fn at(&self, f: f64) -> (f64, f64) {
        (self.begin.0 + f * (self.end.0 - self.begin.0), self.begin.1 + f * (self.end.1 - self.begin.1))
    }

    /// The turn that words along the line have, in radians: the line's own, or half a turn from it where that would stand them on their heads.
    pub(super) fn reading(&self) -> f64 {
        let turn = (self.end.1 - self.begin.1).atan2(self.end.0 - self.begin.0);
        let half = std::f64::consts::PI;
        draw::tidy_angle(if turn > half / 2.0 + 1e-9 {
            turn - half
        } else if turn <= 1e-9 - half / 2.0 {
            turn + half
        } else {
            turn
        })
    }

    /// The line's length.
    pub(super) fn length(&self) -> f64 {
        (self.end.0 - self.begin.0).hypot(self.end.1 - self.begin.1)
    }

    /// The share of the line a date (a serial) stands at.
    pub(super) fn share_of(&self, serial: f64) -> f64 {
        let span = self.finish - self.start;
        if span <= 0.0 { 0.0 } else { (serial - self.start) / span }
    }

    /// The time (a serial, with the part of a day) at the share `f`.
    pub(super) fn day_at(&self, f: f64) -> f64 {
        self.start + f * (self.finish - self.start)
    }

    /// The day (a serial) at the share `f`, rounded to the day.
    pub(super) fn serial_at(&self, f: f64) -> f64 {
        self.day_at(f).round()
    }
}
