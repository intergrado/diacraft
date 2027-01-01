//! The document that a window shows, by the id that `document.list` gives it.

use std::fmt;

/// What the id of a master window begins with.
const MASTER: &str = "master:";

/// The document that a window of a drawing shows: the drawing, or a master in a window of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum ViewDocument {
    #[default]
    Drawing,
    /// The master window with this number, which no other of the session is given.
    Master(u32),
}

impl ViewDocument {
    /// The master window with the id `id`. `None` for the id of another kind of document.
    pub(crate) fn of_master(id: &str) -> Option<ViewDocument> {
        id.strip_prefix(MASTER)?.parse().ok().map(ViewDocument::Master)
    }

    pub(crate) fn is_master(self) -> bool {
        matches!(self, ViewDocument::Master(_))
    }
}

impl fmt::Display for ViewDocument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ViewDocument::Drawing => f.write_str("drawing"),
            ViewDocument::Master(number) => write!(f, "{MASTER}{number}"),
        }
    }
}
