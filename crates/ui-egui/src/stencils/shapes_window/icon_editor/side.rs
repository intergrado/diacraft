//! The mouse button a color of the icon editor is for, and the words it goes by.

/// The mouse button a color is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Left,
    Right,
}

impl Side {
    /// The word of the side in the names of elements and of the Colors dialog's targets.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
        }
    }

    /// The side whose color the target `icon_left` or `icon_right` of `window.colorsDialog` is.
    pub(crate) fn of_target(target: &str) -> Option<Side> {
        match target {
            "icon_left" => Some(Side::Left),
            "icon_right" => Some(Side::Right),
            _ => None,
        }
    }
}
