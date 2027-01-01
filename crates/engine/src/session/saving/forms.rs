//! Which form the file of a drawing holds, and which the versions in its history have.

use std::collections::BTreeMap;

use super::Crossed;
use crate::file::FileFormat;
use crate::history::Form;

/// **Which form the file of a drawing holds** ([`Form`]). The history knows the form of each version, so an Undo or a Redo that goes over a save across finds that the drawing has another form than
/// its file, and the next save writes the file whole ([`Crossed`]).
#[derive(Clone, Debug, Default)]
pub(in crate::session) struct Forms {
    /// The form of the drawing that the file reads as.
    file: Form,
    /// How many forms were made after the first.
    made: u64,
    /// The format of the file that last held each form, for the forms that a save has left.
    left: BTreeMap<Form, Option<FileFormat>>,
}

impl Forms {
    /// What a save must know of a drawing of the form `form`, which stands on this file: `None` when the file has that form too.
    pub(in crate::session) fn crossed(&self, form: Form) -> Option<Crossed> {
        (form != self.file).then(|| Crossed { from: self.left.get(&form).copied().flatten() })
    }

    /// Notes that a save wrote a version of the form `saved` in the place of a file of the format `stood_on` → the form of the file written: another one when the save `crossed`.
    pub(in crate::session) fn note_saved(&mut self, saved: Form, stood_on: Option<FileFormat>, crossed: Option<Crossed>) -> Form {
        self.left.insert(self.file, stood_on);
        self.file = match crossed {
            Some(Crossed { from }) => {
                self.left.insert(saved, from);
                self.made = self.made.saturating_add(1);
                Form(self.made)
            }
            None => saved,
        };
        self.file
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/saving/forms/tests.rs"]
mod tests;
