//! Why the name of a data set is refused: for one of the window's own reasons, which the window looks up where it draws it, or for what a
//! command answered.

use diacraft_i18n::{n_, text};

/// The window's reasons, in the English that programs are told.
const EMPTY: &str = n_!("A data source's name cannot be empty.");

// i18n: {name} is the name typed for a data source
const TAKEN: &str = n_!("Another data source is called \"{name}\". Each data source needs a name of its own.");

/// Why a name is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// The name is empty.
    Empty,
    /// Another data set has the name, ignoring letter case: the name, cut short as it is shown.
    Taken(String),
    /// What the command answered, in the words of the engine.
    Command(String),
}

impl Refusal {
    /// The reason in English, as the window state says it.
    pub(super) fn english(&self) -> String {
        self.filled(EMPTY, TAKEN)
    }

    /// The reason as the window draws it, in its language.
    pub(super) fn shown(&self) -> String {
        self.filled(text(EMPTY), text(TAKEN))
    }

    fn filled(&self, empty: &str, taken: &str) -> String {
        match self {
            Refusal::Empty => empty.to_owned(),
            Refusal::Taken(name) => taken.replace("{name}", name),
            Refusal::Command(why) => why.clone(),
        }
    }
}
