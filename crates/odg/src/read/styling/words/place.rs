//! Where a block of words stands across its area.

use super::Along;

/// Where a block of words stands across its area (`draw:textarea-horizontal-align`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Left,
    Center,
    Right,
    /// The block is as wide as the area.
    Justify,
}

impl Place {
    /// The place a value of the attribute names, `None` for a word the standard does not know.
    pub(crate) fn of(value: &str) -> Option<Place> {
        match value {
            "left" => Some(Place::Left),
            "center" => Some(Place::Center),
            "right" => Some(Place::Right),
            "justify" => Some(Place::Justify),
            _ => None,
        }
    }

    /// The place, or none for a block that is as wide as its area: such a block is placed as one whose style says nothing.
    pub(crate) fn stated(self) -> Option<Place> {
        (self != Place::Justify).then_some(self)
    }

    /// The `VerticalAlign` of words that run down and whose own style says this: the columns from the right side, in the middle, or with the last one at the left (item 2).
    pub(crate) fn columns(self) -> u8 {
        match self {
            Place::Right => 0,
            Place::Center => 1,
            Place::Left | Place::Justify => 2,
        }
    }

    /// Where the block of words that run down stands along its columns when it takes this from a style above the shape's own (item 3): `justify` names no place.
    pub(crate) fn along(self) -> Option<Along> {
        match self {
            Place::Right => Some(Along::Top),
            Place::Center => Some(Along::Middle),
            Place::Left => Some(Along::Bottom),
            Place::Justify => None,
        }
    }
}
