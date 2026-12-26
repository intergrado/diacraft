//! What still fits of the technical details that a drawing keeps when a file is made of it: between the walk that fills
//! the settings and the writer of `diacraft-bpmn`.
//!
//! The writer says what has no place in its file. Here is what it cannot see: that an element is of another kind than the one a detail was read from, and that the drawing says something else
//! where the detail said it. What does not fit is left out of the file, told by its holder, and stays in the drawing. **A detail may hold a password**: nothing here says a value.

mod calls;
mod entry;
mod holders;
mod part;
mod roots;

pub(super) use calls::PlainCalls;

use diacraft_bpmn::write::model::{File, Key};

use crate::draw::Problem;
use crate::solutions::process::settings::Store;

/// Gives `file` the root elements that the entries of its holders lead to, and leaves out of its details what no longer fits. With `settings` off, what other programs have is left out, inside
/// the details too. → the holders of a detail that is not in the file.
pub(super) fn fit(store: &Store<'_>, file: &mut File, settings: bool) -> Result<Vec<Key>, Problem> {
    roots::gather(store, file, settings)?;
    let mut lost = Vec::new();
    holders::fit(file, settings, &mut lost)?;
    Ok(lost)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/details/tests.rs"]
mod tests;
