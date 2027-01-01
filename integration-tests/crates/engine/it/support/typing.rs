//! Typing on a shape as a person does: where its text is locked (`LockTextEdit`) nobody can type on it, and `shape.set_text` refuses a program as it refuses the person.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::draw::{text_view, typing_target};
use diacraft_engine::{EngineError, Session};
use serde_json::json;

/// Types `words` on the shape `id` of page `page` where its text is not locked, and answers whether they were typed. Where it is locked, the call is refused in the words of the lock and nothing
/// changes: no character, no cell and no undo step.
#[track_caller]
pub(crate) fn type_unless_locked(s: &mut Session, page: u32, id: u32, words: &str) -> bool {
    // The words of some groups stand on a member.
    let target = typing_target(s.document().unwrap(), page, id);
    let locked = text_locked(s, page, id) || text_locked(s, page, target);
    let before = s.document().unwrap().clone();
    let steps = s.history().unwrap().undo_len();
    match s.execute("shape.set_text", &json!({ "page": page, "id": id, "text": words })) {
        Ok(_) => {
            assert!(!locked, "shape {id}: typed on a text that is locked");
            assert_eq!(shown_words(s.document().unwrap(), page, target), words, "shape {id}: the words typed");
            true
        }
        Err(EngineError::Failed { msg, .. }) if locked => {
            assert!([id, target].iter().any(|id| msg == format!("the text of shape {id} is locked (its LockTextEdit cell is on)")), "{msg}");
            assert_eq!(s.document().unwrap(), &before, "shape {id}: a refused text changes nothing");
            assert_eq!(s.history().unwrap().undo_len(), steps, "shape {id}: a refused text makes no undo step");
            false
        }
        Err(e) => panic!("shape.set_text on shape {id}: {e}"),
    }
}

/// What the shape `id` of page `page` shows: its characters, with the results of its fields in their places. The title typed on an organization chart's card is its `Title` data, and the card goes on
/// showing it by its field.
fn shown_words(doc: &Document, page: u32, id: u32) -> String {
    let view = text_view(doc, page, id).unwrap();
    let mut chars = view.chars.chars();
    let mut out = String::new();
    let mut taken = 0;
    for field in &view.fields {
        out.extend(chars.by_ref().take(field.at - taken));
        out.push_str(&field.text);
        taken = field.at;
    }
    out.extend(chars);
    out
}

/// Empties the text of the shape `id` on the first page, with its lock taken off first where it has one, as a person would in the ShapeSheet to clear the words a figure shows.
pub(crate) fn clear_words(s: &mut Session, id: u32) {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    crate::run(s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "LockTextEdit", "formula": "0" }));
    crate::run(s, "shape.set_text", json!({ "page": page, "id": id, "text": "" }));
}

/// Whether the `LockTextEdit` of the shape `id` of page `page` reads on, as the shape inherits it from its master or its style.
fn text_locked(s: &Session, page: u32, id: u32) -> bool {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct("LockTextEdit"))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .is_some_and(|v| v != 0.0)
}
