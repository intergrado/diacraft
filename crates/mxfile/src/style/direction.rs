//! A side of a box: `direction` and `gradientDirection`.

/// A side of a box: `direction` and `gradientDirection`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// `east`.
    East,
    /// `south`.
    South,
    /// `west`.
    West,
    /// `north`.
    North,
}

impl Direction {
    pub(super) fn of(word: Option<&str>, default: Direction) -> Direction {
        match word {
            Some("east") => Direction::East,
            Some("south") => Direction::South,
            Some("west") => Direction::West,
            Some("north") => Direction::North,
            _ => default,
        }
    }

    /// The direction that `word` names; `East`, which turns nothing, for a word that names none.
    pub fn named(word: &str) -> Direction {
        Direction::of(Some(word), Direction::East)
    }

    /// Where a place of a drawing is once `direction` has turned the drawing in its box (S-R20): `south` a quarter turn clockwise on the page, `west` a half and `north` three quarters. Both places
    /// are shares from the top left, y down: `(x, y)` of the box the drawing is made in, and what is given of the box as it stands.
    pub fn turned(self, (x, y): (f64, f64)) -> (f64, f64) {
        match self {
            Direction::East => (x, y),
            Direction::South => (1.0 - y, x),
            Direction::West => (1.0 - x, 1.0 - y),
            Direction::North => (y, 1.0 - x),
        }
    }

    /// The place that [`Direction::turned`] takes to `(u, v)`.
    pub fn turned_back(self, (u, v): (f64, f64)) -> (f64, f64) {
        match self {
            Direction::East | Direction::West => self.turned((u, v)),
            Direction::South => Direction::North.turned((u, v)),
            Direction::North => Direction::South.turned((u, v)),
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/style/direction/tests.rs"]
mod tests;
