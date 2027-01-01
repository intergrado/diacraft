//! A way on the page, and the side of a box that faces it (S-R64 point 5).

use crate::model::connectors::ends::{EAST, NORTH, SOUTH, WEST};

/// A way on the page, or the side of a box that faces it, clockwise from the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Left,
    Up,
    Right,
    Down,
}

impl Way {
    /// The way `quarters` quarter turns clockwise from this one.
    pub(super) fn turned(self, quarters: usize) -> Way {
        match (self.index() + quarters) % 4 {
            0 => Way::Left,
            1 => Way::Up,
            2 => Way::Right,
            _ => Way::Down,
        }
    }

    /// Its place clockwise from the left.
    pub(super) fn index(self) -> usize {
        match self {
            Way::Left => 0,
            Way::Up => 1,
            Way::Right => 2,
            Way::Down => 3,
        }
    }

    /// Its bit among the sides of `port_sides`.
    pub(super) fn bit(self) -> u8 {
        match self {
            Way::Left => WEST,
            Way::Up => NORTH,
            Way::Right => EAST,
            Way::Down => SOUTH,
        }
    }

    pub(super) fn opposite(self) -> Way {
        self.turned(2)
    }

    /// Whether it is level: left or right.
    pub(super) fn is_level(self) -> bool {
        matches!(self, Way::Left | Way::Right)
    }

    /// The sign of its step along its axis: x for a level way, else y, which grows down the page.
    pub(super) fn sign(self) -> f64 {
        if matches!(self, Way::Left | Way::Up) { -1.0 } else { 1.0 }
    }
}
