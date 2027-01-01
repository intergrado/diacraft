//! What `draw:textarea-vertical-align` says.

use super::Along;

/// What `draw:textarea-vertical-align` says, where the standard knows the word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Height {
    Top,
    Middle,
    Bottom,
    Justify,
}

impl Height {
    /// The value of the attribute, `None` for a word the standard does not know.
    pub(crate) fn of(value: &str) -> Option<Height> {
        match value {
            "top" => Some(Height::Top),
            "middle" => Some(Height::Middle),
            "bottom" => Some(Height::Bottom),
            "justify" => Some(Height::Justify),
            _ => None,
        }
    }

    /// The `VerticalAlign` of words that run across: `justify` stands them at the top, as LibreOffice draws it.
    pub(crate) fn across(self) -> u8 {
        match self {
            Height::Top | Height::Justify => 0,
            Height::Middle => 1,
            Height::Bottom => 2,
        }
    }

    /// The `VerticalAlign` of words that run down and take it from a style above their own: the columns at the right, in the middle or at the left (item 3).
    pub(crate) fn columns(self) -> u8 {
        match self {
            Height::Top => 0,
            Height::Middle => 1,
            Height::Bottom | Height::Justify => 2,
        }
    }

    /// Where the shape's own style stands the block of words that run down along its columns (item 2): `justify` names no place.
    pub(crate) fn along(self) -> Option<Along> {
        match self {
            Height::Top => Some(Along::Top),
            Height::Middle => Some(Along::Middle),
            Height::Bottom => Some(Along::Bottom),
            Height::Justify => None,
        }
    }
}
