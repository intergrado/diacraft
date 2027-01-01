//! What a copy in the store holds.

use serde::{Deserialize, Serialize};

/// What a copy in the store holds, as its details name it. Details that name nothing are a drawing's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(from = "String", into = "&'static str")]
pub(in crate::files::recovery) enum CopyKind {
    #[default]
    Drawing,
    Stencil,
    /// What a newer version of the program wrote, and this one does not know.
    Unknown,
}

impl CopyKind {
    /// The word of the details and of the window's state.
    pub(in crate::files::recovery) fn word(self) -> &'static str {
        match self {
            CopyKind::Drawing => "drawing",
            CopyKind::Stencil => "stencil",
            CopyKind::Unknown => "unknown",
        }
    }
}

impl From<String> for CopyKind {
    fn from(word: String) -> CopyKind {
        [CopyKind::Drawing, CopyKind::Stencil].into_iter().find(|kind| kind.word() == word).unwrap_or(CopyKind::Unknown)
    }
}

impl From<CopyKind> for &'static str {
    fn from(kind: CopyKind) -> &'static str {
        kind.word()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/files/recovery/store/copy_kind/tests.rs"]
mod tests;
