//! What a list of stencils in a file told when the file was opened: for the words of the answer and for its `stencils` field.

use crate::template;

/// What a list of stencils in a file told when the file was opened: for the words of the answer and for its `stencils` field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Told {
    /// How many names were not opened (a path, a stencil file's id, a repeat, nothing built in): counted and never followed.
    pub(super) ignored: usize,
    /// Whether the list named more than is looked at (`template::MAX_NAMES` entries, the first 4 KiB).
    pub(super) cut: bool,
    /// Whether the answer of `file.open` says which stencils were opened: for a template always, and for a drawing when its file named them or its masters made more open than
    /// a new session has.
    pub(super) report: bool,
    /// What the file is called in the words: `template` or `file`.
    pub(super) what: &'static str,
    /// In words, the bundled stencils that the file names and that could not be read: a fault of this build, or no room.
    pub(super) not_opened: Vec<String>,
}

impl Told {
    /// The one warning about the list, or `None` when it said nothing that was left: names that were not opened and that never are followed, and a list longer than is looked at.
    pub(super) fn words(&self) -> Option<String> {
        let mut said: Vec<String> = self.not_opened.clone();
        if self.ignored > 0 {
            said.push(crate::counted!(
                self.ignored,
                // i18n: what = template | file
                // i18n: The words in brackets name a command (stencil.open), which stays as it is.
                "{n} stencil name in the {what} was not opened: a name is opened only when it is the id of a built-in stencil, and is never followed to a file (open a stencil file with stencil.open)",
                "{n} stencil names in the {what} were not opened: a name is opened only when it is the id of a built-in stencil, and is never followed to a file (open a stencil file with stencil.open)",
                what = self.what
            ));
        }
        if self.cut {
            said.push(format!(
                // i18n: what = template | file
                crate::said!("the list of stencils in the {what} names more than DiaCraft looks at: only the first {most} names (within the first 4 KiB) were looked at"),
                what = self.what,
                most = template::MAX_NAMES
            ));
        }
        (!said.is_empty()).then(|| said.join("; "))
    }
}

/// Why a VSDX file of another kind is not taken as a template.
pub(super) fn not_a_vsdx_template(word: &str) -> String {
    format!(
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        // i18n: word = drawing | drawing that allows macros | stencil | stencil that allows macros
        crate::said!("this is a {word}, not a template: open it with file.open, or choose a .vstx or .vstm file"),
        word = word
    )
}

/// Why a `.diacraft` file of another kind is not taken as a template.
pub(super) fn not_a_template(word: &str) -> String {
    format!(
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        // i18n: word = drawing | stencil
        crate::said!("this is a DiaCraft {word}, not a template: open it with file.open, or choose a .diacraft-template, .vstx or .vstm file"),
        word = word
    )
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/told/tests.rs"]
mod tests;
