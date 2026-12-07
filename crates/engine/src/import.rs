//! Shared bounded import report, serialization and presentation dispatch.
use crate::shown;
use serde_json::{Value, json};
/// The cases of a class that the `imported` field keeps, and the most a sentence names.
pub const CASES_KEPT: usize = 5;

/// The most notes the field holds, whatever a result it is read from claims: the reader has fewer than sixty classes.
pub const MAX_NOTES: usize = 128;

/// The longest the file's name is, in characters, in a sentence.
const NAME_CHARS: usize = 64;

/// The longest a case is, in characters, in a sentence.
const CASE_CHARS: usize = 120;

/// The longest a class's word is, in characters, read back from a result.
const CLASS_CHARS: usize = 64;

/// What the open of a file did beside the drawing: the classes the reader noted, with the finish's, and the connectors the engine routed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Imported {
    /// The file's name as the person knows it (`flow.drawio`), escaped and cut; empty when it has none.
    pub name: String,
    /// The classes that applied, each once, in the order of the sentences.
    pub notes: Vec<Note>,
    /// The right-angle connectors the engine routed again, so that their bends may differ from the file's.
    pub routed: u64,
    /// The right-angle connectors the engine could not route (past the most one open routes, or a route it would not make): they keep the route the reader gave them.
    pub left_unrouted: u64,
}

/// One class that applied: how many times, and the first cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The class's word (`drawio_shape_approximated`).
    pub class: String,
    /// How many times it happened.
    pub count: u64,
    /// The first [`CASES_KEPT`] cases the reader named, escaped and cut.
    pub cases: Vec<String>,
}

impl Imported {
    /// How many times the reader and the finish noted something: the open's `warning_count`.
    pub fn warning_count(&self) -> u64 {
        self.notes.iter().fold(0u64, |sum, n| sum.saturating_add(n.count))
    }

    /// The result's `imported` field: `{name, notes: [{class, count, cases}], routed, left_unrouted}`.
    pub fn to_json(&self) -> Value {
        let notes: Vec<Value> = self.notes.iter().map(|n| json!({ "class": n.class, "count": n.count, "cases": n.cases })).collect();
        json!({ "name": self.name, "notes": notes, "routed": self.routed, "left_unrouted": self.left_unrouted })
    }

    /// The `imported` field of a result, or `None` for a value that is not one. Bounded whatever it holds: at most [`MAX_NOTES`] notes, and at most
    /// [`CASES_KEPT`] entries of each note's cases examined, of which the texts are kept, each cut.
    pub fn from_json(value: &Value) -> Option<Imported> {
        let name = shown(value.get("name")?.as_str()?, NAME_CHARS);
        let mut notes = Vec::new();
        for entry in value.get("notes")?.as_array()?.iter().take(MAX_NOTES) {
            let class = shown(entry.get("class")?.as_str()?, CLASS_CHARS);
            let cases = entry.get("cases")?.as_array()?.iter().take(CASES_KEPT).filter_map(Value::as_str).map(|c| shown(c, CASE_CHARS)).collect();
            notes.push(Note { class, count: entry.get("count")?.as_u64()?, cases });
        }
        Some(Imported { name, notes, routed: value.get("routed")?.as_u64()?, left_unrouted: value.get("left_unrouted")?.as_u64()? })
    }
}
/// Sentences describing changes made during an import.
pub fn what_changed(imported: &Imported) -> Vec<String> {
    crate::drawiofile::words::legacy_changes(imported)
}
/// The import card including its save guidance.
pub fn words(imported: &Imported) -> Vec<String> {
    crate::drawiofile::words::legacy_words(imported)
}
