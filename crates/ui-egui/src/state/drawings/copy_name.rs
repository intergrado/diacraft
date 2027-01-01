//! The name of a drawing that is named after another: a copy of a file, or a recovered drawing.

use diacraft_i18n::{filled, tl};

/// What a drawing that has no file of its own is named after: the plain name, and what became of the drawing of that name. The words are made when the name is shown,
/// in the display language of that moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CopyName {
    /// A copy of the file of this name (Open a copy): "Copy of plan.vsdx".
    OfFile(String),
    /// A recovery copy of the drawing of this name: "Drawing1 (Recovered)". The name is the one without these words, which the next recovery copy keeps.
    Recovered(String),
}

impl CopyName {
    /// The name as the window shows it.
    pub(crate) fn words(&self) -> String {
        match self {
            CopyName::OfFile(name) => filled(tl!("Copy of {name}"), &[("name", name)]),
            // i18n: {name}: the name of the drawing a recovery copy was made of.
            CopyName::Recovered(name) => filled(tl!("{name} (Recovered)"), &[("name", &diacraft_engine::shown(name, 48))]),
        }
    }
}
