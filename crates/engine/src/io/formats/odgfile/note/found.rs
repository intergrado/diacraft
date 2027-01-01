//! What a drawing holds that a LibreOffice save would drop, counted by shape.

use super::WHAT_A_SAVE_DOES;
use crate::import::of_count;
use crate::{counted, said};
use serde_json::{Value, json};

/// The `class` of the note in the save's `notes`.
pub(crate) const CLASS: &str = "libreoffice_would_drop";

/// The sentence that begins the note, before what a LibreOffice save does: `{list}` is what the drawing holds, as [`words`] lists it.
const HOLDS: &str = said!("This drawing holds behavior that a LibreOffice save would drop: {list}.");

/// What is added where the count stopped before the whole drawing was counted.
const PERHAPS_MORE: &str = said!("(and perhaps more: the drawing is too large to count it all)");

/// What a drawing holds that a LibreOffice save would drop, counted by shape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    /// Shapes with a formula that names another shape.
    pub cross_shape_formulas: u64,
    /// Shapes with shape data (`Property` rows, or `User` rows beside the route marker and the marker of doubled points).
    pub shape_data: u64,
    /// The steps the count took (the cost a test holds to the size of the drawing).
    pub steps: u64,
    /// The count stopped at the bound of steps: what was found stands.
    pub stopped: bool,
}

impl Found {
    /// Whether the drawing holds anything a LibreOffice save would drop.
    pub(crate) fn any(&self) -> bool {
        self.cross_shape_formulas > 0 || self.shape_data > 0
    }
}

/// The shapes with a formula that reads another shape and those with data rows, each counted in words as `say` gives it, and listed.
fn listed(shapes: u64, data: u64, say: &dyn Fn(&str) -> String) -> String {
    let formulas = counted!("{n} shape with a formula that reads another shape", "{n} shapes with formulas that read other shapes");
    let rows = counted!("{n} shape with data rows", "{n} shapes with data rows");
    let held: Vec<String> = [(shapes, formulas), (data, rows)].into_iter().filter(|(n, _)| *n > 0).map(|(n, pair)| say(&of_count(pair, n))).collect();
    held.join(", ")
}

/// What was found, listed as a program reads it: "2 shapes with formulas that read other shapes, 1 shape with data rows".
fn parts(found: &Found) -> String {
    listed(found.cross_shape_formulas, found.shape_data, &str::to_owned)
}

/// The words of a note that `list` is held, the count `stopped` short or not: each piece as `say` gives it, so that a window says it in its language.
fn words(mut list: String, stopped: bool, say: &dyn Fn(&str) -> String) -> String {
    if stopped {
        list.push(' ');
        list.push_str(&say(PERHAPS_MORE));
    }
    format!("{} {}", say(&HOLDS.replace("{list}", &list)), say(WHAT_A_SAVE_DOES))
}

/// The note for what was found, as the save reports it: `None` when the drawing holds nothing a LibreOffice save would drop.
pub(crate) fn note(found: &Found) -> Option<Value> {
    found.any().then(|| {
        json!({
            "class": CLASS,
            "words": words(parts(found), found.stopped, &str::to_owned),
            "cross_shape_formulas": found.cross_shape_formulas,
            "shape_data": found.shape_data,
        })
    })
}

/// The words of the `note` of a save's result, each piece of it as `say` gives it: `None` for a value that is no such note.
pub fn drop_note_words(note: &Value, say: &dyn Fn(&str) -> String) -> Option<String> {
    if note.get("class")?.as_str()? != CLASS {
        return None;
    }
    let count = |key: &str| note.get(key).and_then(Value::as_u64);
    let stopped = note.get("words")?.as_str()?.contains(PERHAPS_MORE);
    Some(words(listed(count("cross_shape_formulas")?, count("shape_data")?, say), stopped, say))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/note/found/tests.rs"]
mod tests;
