//! A side of an activity, in the order of the edges of a container, with the words and the edge numbers that name it.

/// A side of an activity, in the order of the edges of a container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    /// The sides, in the order of the edges of a container.
    pub const ALL: [Side; 4] = [Side::Left, Side::Right, Side::Top, Side::Bottom];

    /// The word of the side in a command.
    pub fn word(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
            Side::Top => "top",
            Side::Bottom => "bottom",
        }
    }

    /// The side of the edge `edge` of a container (0 to 3).
    pub fn of_edge(edge: usize) -> Option<Side> {
        Side::ALL.get(edge).copied()
    }

    /// The edge of a container that the side is.
    pub fn edge(self) -> usize {
        match self {
            Side::Left => 0,
            Side::Right => 1,
            Side::Top => 2,
            Side::Bottom => 3,
        }
    }

    pub(super) fn is_upright(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/attached/side/tests.rs"]
mod tests;
