//! What an open says of the drawing it has read, whatever the type of its file: the notes that no reader makes.

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::file::WARNINGS_SHOWN;
use crate::solutions::process::resources::List;
use crate::theme::pages_missing_their_set;

/// Puts the notes on the drawing of `s` in front of the warnings of the open's answer `result`.
pub(in crate::cmd::file) fn add(s: &Session, result: &mut Value) {
    let Some(doc) = s.document() else { return };
    for note in [missing_colour_sets(doc), resources_left_out(doc)].into_iter().flatten() {
        put_first(result, &note);
    }
}

/// A page that takes a custom set of theme colours the drawing does not hold is drawn with its theme's own colours, and the open says so. The cells stay as
/// read.
fn missing_colour_sets(doc: &Document) -> Option<String> {
    let pages = pages_missing_their_set(doc).len();
    (pages > 0).then(|| {
        format!(
            crate::said!("{pages} page(s) take custom theme colors that the drawing does not hold, so their theme's own colors are drawn"),
            pages = &pages
        )
    })
}

/// The rows of a list of resources that are no resource DiaCraft can show: past the most, with no name or with a number too high. They stay in the drawing.
fn resources_left_out(doc: &Document) -> Option<String> {
    let rows = List::read(doc).left_out;
    (rows > 0).then(|| {
        // i18n: A row is a line of the list of resources of the drawing.
        format!(crate::said!("{rows} row(s) of the drawing's list of resources cannot be shown in it and are kept as they are"), rows = &rows)
    })
}

/// Puts `note` in front, where it is not cut: a reader's warning makes room for it.
fn put_first(result: &mut Value, note: &str) {
    let Some(file) = result.get_mut("file").and_then(Value::as_object_mut) else { return };
    let count = file.get("warning_count").and_then(Value::as_u64).unwrap_or(0);
    file.insert("warning_count".to_owned(), json!(count.saturating_add(1)));
    if let Some(list) = file.entry("warnings").or_insert_with(|| json!([])).as_array_mut() {
        list.insert(0, json!(note));
        if list.len() > WARNINGS_SHOWN {
            // Those the open makes itself stand first or last, two at the most in front: the one after them is a reader's.
            list.remove(3);
        }
    }
}
