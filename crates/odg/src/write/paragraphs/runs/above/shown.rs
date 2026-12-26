//! The colour that a run which names none shows, by the sheets above it.

/// The black of letters that no level gives a colour, and of automatic letters where the ground they stand on is not known.
const BLACK: &str = "#000000";

/// The colour that a run which names none shows, by the sheets above it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::write::paragraphs::runs) enum Shown {
    /// Nobody looked: a share of transparency is written as it is.
    #[default]
    Unasked,
    /// The automatic one.
    Automatic,
    /// The root style's.
    OfTheRoot(String),
    /// The one that a level under the root gives.
    Given,
}

impl Shown {
    /// The colour that a share of a run that names none is written with (item 3), and `None` where the share stands under a colour already. `marked` says that the run's own
    /// colour is the automatic one, whatever stands above it.
    pub(in crate::write::paragraphs::runs) fn beside_a_share(&self, marked: bool) -> Option<&str> {
        match self {
            Shown::Unasked => None,
            Shown::OfTheRoot(hex) if !marked => Some(hex),
            Shown::Given if !marked => None,
            Shown::Automatic | Shown::OfTheRoot(_) | Shown::Given => Some(BLACK),
        }
    }
}
