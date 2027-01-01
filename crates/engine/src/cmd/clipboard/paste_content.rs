//! `edit.paste_external`: what a window read from another program, put on a page (`draw/copy/external.rs`), or its text into the shapes selected (`draw/copy/external/into_shape.rs`).

use diacraft_doc::ShapeRef;
use serde_json::{Value, json};

use super::paste_answer;
use crate::Session;
use crate::cmd::params::{listed_ids, optional_number, optional_whole, step_label};
use crate::draw;
use crate::error::{Result, bad, failed};
use crate::external::Content;

/// Puts on the page what a window read from another program → `{page, ids, created}`, and `notes` when it left something out, as one undo step; a list that held no picture changes nothing. Text
/// pasted while shapes are selected goes into each of them, with its formats: their `ID`s are `ids`, nothing is created, and `notes` says why a shape kept its words.
pub(super) fn paste_external(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.paste_external";
    let at = (optional_number(p, "x", ID)?, optional_number(p, "y", ID)?);
    let at = match at {
        (Some(x), Some(y)) => Some((x, y)),
        (None, None) => None,
        _ => return Err(bad(ID, "`x` and `y` go together: give both or neither")),
    };
    let selected = listed_ids(p, "selected", ID)?;
    let step = step_label(p, "Paste", ID)?;
    let (content, last) = s.incoming().ok_or_else(|| failed(ID, "nothing was received from another program"))?;
    let doc = s.document_or(ID)?;
    let page = match optional_whole(p, "page", ID)? {
        Some(page) => page,
        None => doc.first_foreground_page().map(|first| first.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
    };
    if let Content::Text(text) = &content.content {
        let (targets, refused) = draw::text_targets(doc, page, &selected).map_err(|problem| problem.into_engine(ID))?;
        if !targets.is_empty() {
            let notes: Vec<String> = content.notes.iter().cloned().chain(refused).collect();
            return paste_into(s, page, &targets, draw::Words { text, spans: &content.formats }, step, &notes);
        }
        // Every shape selected keeps its words: nothing is pasted, and the refusals say why.
        if !refused.is_empty() {
            return Err(failed(ID, refused.join("; ")));
        }
    }
    let centre = draw::external_centre(doc, page, at, last).map_err(|problem| problem.into_engine(ID))?;
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let pasted = s.edit_if(step, |doc| {
        let pasted = draw::insert_external(doc, page, &content, centre, above, follow).map_err(|problem| problem.into_engine(ID))?;
        let changed = !pasted.ids.is_empty();
        // A copied SVG file pasted as a picture shows its PNG stand-in; a cache, no part of the step.
        if changed {
            crate::picture_standin::fill_page(doc, page, crate::picture_standin::OPEN);
        }
        Ok((pasted, changed))
    })?;
    s.note_id(page, pasted.highest);
    // A paste that added nothing put it nowhere.
    if !pasted.ids.is_empty() {
        s.pasted_incoming(centre);
    }
    Ok(paste_answer(page, &pasted))
}

/// Gives each shape of `targets` the words in place of all that it had, with their formats, as one step named `step` (Paste, or Paste Special). Words that they all show already, in those
/// formats, change nothing and are no step.
fn paste_into(s: &mut Session, page: u32, targets: &[(u32, ShapeRef)], words: draw::Words<'_>, step: &str, notes: &[String]) -> Result<Value> {
    const ID: &str = "edit.paste_external";
    let places: Vec<ShapeRef> = targets.iter().map(|(_, at)| at.clone()).collect();
    s.edit_if(step, |doc| {
        draw::note_typing();
        let changed = draw::put_words(doc, page, &places, words).map_err(|problem| problem.into_engine(ID))?;
        Ok(((), changed))
    })?;
    let ids: Vec<u32> = targets.iter().map(|(id, _)| *id).collect();
    let mut answer = json!({ "page": page, "ids": ids, "created": 0 });
    if !notes.is_empty()
        && let Some(map) = answer.as_object_mut()
    {
        map.insert("notes".to_owned(), json!(notes));
    }
    Ok(answer)
}
