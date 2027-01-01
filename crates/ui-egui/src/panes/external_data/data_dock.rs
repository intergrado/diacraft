//! The two places of the External Data window that its command takes and the person's settings keep.

use crate::panes::Side;

/// The two places of the External Data window that its command takes and the person's settings keep. At the left or above the drawing it docks as every pane does, for as long as the
/// program runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DataDock {
    /// Below the drawing area.
    #[default]
    Bottom,
    /// At the right of the drawing area.
    Right,
}

impl DataDock {
    /// The word the command, the settings and the window state call it.
    pub(crate) const fn word(self) -> &'static str {
        self.side().word()
    }

    pub(crate) fn from_word(word: &str) -> Option<DataDock> {
        [DataDock::Bottom, DataDock::Right].into_iter().find(|d| d.word() == word)
    }

    /// The side of the drawing it is.
    pub(crate) const fn side(self) -> Side {
        match self {
            DataDock::Bottom => Side::Bottom,
            DataDock::Right => Side::Right,
        }
    }

    /// The place at `side`; `None` for a side the settings do not keep.
    pub(crate) fn of(side: Side) -> Option<DataDock> {
        [DataDock::Bottom, DataDock::Right].into_iter().find(|d| d.side() == side)
    }
}
