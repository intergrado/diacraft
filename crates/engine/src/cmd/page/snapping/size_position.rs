//! What the Size & Position window sends a line guide through `guide.move`: its pin, or its orientation (`docs/commands/page.md`, "Guides").

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::given;
use crate::Session;
use crate::cmd::params::{known_keys, optional_number, target_page};
use crate::cmd::{required_text, required_u32};
use crate::error::{Result, bad};
use crate::snap::guides::{Orientation, move_guide_pin, turn_guide};
use crate::undo_label;

const ID: &str = "guide.move";

/// Puts a line guide's pin (`pin`) → `{page, id, moved, locked?, says?}`, or turns it (`orientation`) → `{page, id, turned, released, notes?}`.
pub(super) fn pin_or_orientation(s: &mut Session, p: &Value) -> Result<Value> {
    if ["ids", "at", "x", "y", "dx", "dy"].iter().any(|key| given(p, key)) || (given(p, "pin") && given(p, "orientation")) {
        return Err(bad(ID, "give `pin` or `orientation` with `id`, and none of `ids`, `at`, `x`, `y`, `dx` and `dy`"));
    }
    let id = required_u32(p, "id", ID)?;
    let page = target_page(s, p, &[id], ID)?;
    if given(p, "pin") { move_pin(s, p, page, id) } else { turn(s, p, page, id) }
}

/// The pin typed: an axis left out stays, and a locked axis is not written and is told as `shape.place` tells it.
fn move_pin(s: &mut Session, p: &Value, page: u32, id: u32) -> Result<Value> {
    let Some(pin @ Value::Object(map)) = p.get("pin") else { return Err(bad(ID, "`pin` must be an object {x, y}")) };
    known_keys(map, &["x", "y"], "`pin`", "it takes x and y", ID)?;
    let wanted = (optional_number(pin, "x", ID)?, optional_number(pin, "y", ID)?);
    if wanted == (None, None) {
        return Err(bad(ID, "`pin` needs `x`, `y` or both"));
    }
    s.edit_if(undo_label::SIZE_POSITION, |doc| {
        let done = move_guide_pin(doc, page, id, wanted).map_err(|problem| problem.into_engine(ID))?;
        crate::cmd::protect::held_whole(ID, done.moved, &done.locked)?;
        let mut out = json!({ "page": page, "id": id, "moved": done.moved });
        crate::cmd::shape::note_move_locks(&done.locked, &mut out);
        Ok((out, done.moved))
    })
}

/// The orientation chosen.
fn turn(s: &mut Session, p: &Value, page: u32, id: u32) -> Result<Value> {
    let to = match required_text(p, "orientation", ID)? {
        "horizontal" => Orientation::Horizontal,
        "vertical" => Orientation::Vertical,
        "rotated" => Orientation::Rotated,
        _ => return Err(bad(ID, "`orientation` must be `horizontal`, `vertical` or `rotated`")),
    };
    let edit = move |doc: &mut Document| turned(doc, page, id, to);
    // Rotated, chosen while the list shows Horizontal or Vertical, changes nothing and is a step all the same.
    if to == Orientation::Rotated {
        s.edit_always(undo_label::SIZE_POSITION, |doc| edit(doc).map(|(out, _)| out))
    } else {
        s.edit_if(undo_label::SIZE_POSITION, edit)
    }
}

/// Turns the guide in the document: the answer and whether anything changed.
fn turned(doc: &mut Document, page: u32, id: u32, to: Orientation) -> Result<(Value, bool)> {
    let done = turn_guide(doc, page, id, to).map_err(|problem| problem.into_engine(ID))?;
    let mut out = json!({ "page": page, "id": id, "turned": done.turned, "released": done.released });
    if done.released > 0
        && let Some(map) = out.as_object_mut()
    {
        map.insert("notes".to_owned(), json!([released_words(done.released)]));
    }
    Ok((out, done.turned))
}

/// How many shapes were let go.
fn released_words(n: usize) -> String {
    crate::counted!(n, "{n} shape held to the guide was let go where it stands", "{n} shapes held to the guide were let go where they stand")
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/page/snapping/size_position/tests.rs"]
mod tests;
