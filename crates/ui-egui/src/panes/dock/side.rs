//! A side of the drawing area at which a pane docks.

/// A side of the drawing area at which a pane docks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    /// The sides in the order in which their docks are drawn and F6 goes through them.
    pub const ALL: [Side; 4] = [Side::Left, Side::Right, Side::Top, Side::Bottom];

    /// The word the commands and the window state call it.
    pub const fn word(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
            Side::Top => "top",
            Side::Bottom => "bottom",
        }
    }

    pub(crate) fn from_word(word: &str) -> Option<Side> {
        Side::ALL.into_iter().find(|side| side.word() == word)
    }

    /// Its place in a list with one entry for each side.
    pub(crate) const fn index(self) -> usize {
        match self {
            Side::Left => 0,
            Side::Right => 1,
            Side::Top => 2,
            Side::Bottom => 3,
        }
    }

    /// Whether the dock stands beside the drawing, with its panes one above another. The docks above and below it have theirs side by side.
    pub(crate) const fn is_upright(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/dock/side/tests.rs"]
mod tests;
