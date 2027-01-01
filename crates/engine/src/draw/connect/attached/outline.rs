//! The outline of an activity as an event stands on it: which side it is on, how far along, and where that place is when the activity has another size. Everything is in the frame of the activity, whose
//! bottom left corner is (0, 0), so a turn and a flip take the side with them.

use super::side::Side;
use crate::draw::route::P;

/// How much nearer one side must be than another to be the nearer one.
const NEARER: f64 = 1.0e-7;

/// A place at a side of an activity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub(super) side: Side,
    /// How far along the side, from its left or its bottom end.
    pub(super) along: f64,
    /// How far outside the line; less than 0 inside the activity.
    pub(super) off: f64,
}

/// The box of an activity in its own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Outline {
    pub(super) width: f64,
    pub(super) height: f64,
}

impl Outline {
    /// The point of a place, held to its side: a place past an end of the side is at that end.
    pub(super) fn place(self, spot: Spot) -> P {
        let length = if spot.side.is_upright() { self.height } else { self.width };
        // `min` and `max`, and no `clamp`: a file may hold a size below 0.
        let along = spot.along.min(length).max(0.0);
        match spot.side {
            Side::Left => (-spot.off, along),
            Side::Right => (self.width + spot.off, along),
            Side::Top => (along, self.height + spot.off),
            Side::Bottom => (along, -spot.off),
        }
    }

    /// Where the point `p` is as a place at `side`.
    pub(super) fn spot(self, p: P, side: Side) -> Spot {
        let (along, off) = match side {
            Side::Left => (p.1, -p.0),
            Side::Right => (p.1, p.0 - self.width),
            Side::Top => (p.0, p.1 - self.height),
            Side::Bottom => (p.0, -p.1),
        };
        Spot { side, along, off }
    }

    /// The point `p` as a place at the side nearest to it; `favour` is that side where it is as near as another.
    pub(super) fn nearest(self, p: P, favour: Option<Side>) -> Spot {
        let mut best = self.spot(p, favour.unwrap_or(Side::Left));
        for side in Side::ALL {
            let spot = self.spot(p, side);
            if self.gap(p, spot) < self.gap(p, best) - NEARER {
                best = spot;
            }
        }
        best
    }

    /// How far the point `p` is from the outline.
    pub(super) fn distance(self, p: P) -> f64 {
        self.gap(p, self.nearest(p, None))
    }

    /// How far the point `p` is from the side of `spot`, which is the place of `p` at that side.
    fn gap(self, p: P, spot: Spot) -> f64 {
        let on = self.place(Spot { off: 0.0, ..spot });
        (p.0 - on.0).hypot(p.1 - on.1)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/attached/outline/tests.rs"]
mod tests;
