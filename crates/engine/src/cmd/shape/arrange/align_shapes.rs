//! `shape.align_shapes`: both directions of Align Shapes and its guide, as one undo step (`docs/commands/shapes.md`, "Aligning in both directions").

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_bool, required_ids, target_page};
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::draw::{self, Align, Ways};
use crate::error::{Result, bad};
use crate::undo_label;

const ID: &str = "shape.align_shapes";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "shape.align_shapes",
        "Align Shapes in Both Directions",
        ["Home", "Arrange"],
        None,
        "ids: array of whole numbers, two or more shapes. The first one named stays and the others move to it, across the page and down it at once. A guide named is left out; horizontal: text, \
         optional, left, center, right or none (the default); vertical: text, optional, top, middle, bottom or none (the default); guide: true or false, optional. With true a guide is made at the \
         place of the shape that stays, a guide point for two directions and a line guide for one, and every shape is held to it, the one that stays too. The answer then has guides (the guide's \
         `ID`), held (the shapes glued to it) and loose (those no guide can hold: a line, a member of a group, a turned shape whose outline is off the guide or a shape a move lock kept off its guide). With none twice nothing changes \
         and no step is made. When the move locks hold all that is left to move, it fails in the words that say why. A shape that goes into or out of a container joins or leaves it, in the same undo \
         step, and a container on a locked layer is passed over and named in the answer's notes; page: whole number, optional. The id of the page (default: the first page holding all the shapes)",
        has_document,
        align_shapes
    )]
}

/// The way `p` gives for `key`, one of `words` for the edges and middles of one direction, or `none`; left out it is `none`.
fn way(p: &Value, key: &str, words: [(&str, Align); 3]) -> Result<Option<Align>> {
    let Some(word) = optional_text(p, key, ID)? else { return Ok(None) };
    if word == "none" {
        return Ok(None);
    }
    let found = words.iter().find(|(name, _)| *name == word).map(|(_, way)| *way);
    found.map(Some).ok_or_else(|| bad(ID, format!("`{key}` must be `{}`, `{}`, `{}` or `none`", words[0].0, words[1].0, words[2].0)))
}

/// Aligns shapes in both directions → `{page, moved, guides?, held?, loose?, locked?, says?, notes?}`, one undo step. Shapes already in place make no undo step, but for the guide of a call
/// that makes one.
fn align_shapes(s: &mut Session, p: &Value) -> Result<Value> {
    let ids = required_ids(p, "ids", ID)?;
    let ways = Ways {
        across: way(p, "horizontal", [("left", Align::Left), ("center", Align::Center), ("right", Align::Right)])?,
        down: way(p, "vertical", [("top", Align::Top), ("middle", Align::Middle), ("bottom", Align::Bottom)])?,
    };
    let guide = optional_bool(p, "guide", ID)?.unwrap_or(false);
    let page = target_page(s, p, &ids, ID)?;
    let above = if guide { s.id_floor(page) } else { 0 };
    let out = s.edit_if(undo_label::ALIGN_SHAPES, |doc| {
        let before = doc.clone();
        let done = draw::align_both(doc, page, &ids, ways, guide, above).map_err(|problem| problem.into_engine(ID))?;
        let passed =
            crate::cmd::shape::placement::arrive_placed(doc, &before, page, &ids, &done.moved.moved).map_err(|problem| problem.into_engine(ID))?;
        if !done.moved.moved.is_empty() {
            // A member moved goes on following its group.
            draw::tie_again(doc, &before, page).map_err(|problem| problem.into_engine(ID))?;
        }
        let changed = !done.moved.moved.is_empty() || done.guide.is_some();
        crate::cmd::protect::held_whole(ID, changed, &done.moved.locked)?;
        let mut out = json!({ "page": page, "moved": done.moved.moved.len() });
        if let Some(made) = done.guide {
            out["guides"] = json!([made]);
            out["held"] = json!(done.held);
            out["loose"] = json!(done.loose);
        }
        crate::cmd::shape::placement::note_placed(doc, &before, page, &ids, &passed, &mut out).map_err(|problem| problem.into_engine(ID))?;
        crate::cmd::shape::note_move_locks(&done.moved.locked, &mut out);
        crate::cmd::protect::note_guarded(&done.moved.guarded, &mut out);
        Ok((out, changed))
    })?;
    // No later shape takes the `ID` of a guide made here (`Session::id_floor`).
    if let Some(made) = out["guides"].as_array().and_then(|list| list.first()).and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok()) {
        s.note_id(page, made);
    }
    Ok(out)
}
