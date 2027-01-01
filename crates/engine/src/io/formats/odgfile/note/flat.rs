//! The warnings of a save for the writer's notes, with the way out of data a flat drawing has no place for.

use crate::said;
use diacraft_odg::SaveNote;

/// What a person does about data a flat drawing has no place for.
const KEEP_THEM: &str = said!("Save the drawing as .diacraft, .odg or .vsdx to keep them.");

/// Adds the words of the writer's `notes` to `warnings`. The note of data a flat file has no place for goes before every other warning, with the way out, so that a person is
/// never told only that the drawing was saved. → whether there is one: the file then lacks data the drawing holds.
pub(crate) fn add_warnings(warnings: &mut Vec<String>, notes: &[SaveNote]) -> bool {
    let mut lost = false;
    for note in notes {
        if matches!(note, SaveNote::NotInAFlatFile(_)) {
            warnings.insert(0, format!("{}. {KEEP_THEM}", capitalised(&note.to_string())));
            lost = true;
        } else {
            warnings.push(note.to_string());
        }
    }
    lost
}

fn capitalised(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/note/flat/tests.rs"]
mod tests;
