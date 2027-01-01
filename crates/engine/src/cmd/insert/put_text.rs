//! `text.insert`: characters put in a shape's text, at a point or in place of a range of it, and in a face of their own when one is named.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_whole, target_page};
use crate::cmd::{optional_text, required_text, required_u32};
use crate::draw;
use crate::error::{Result, bad, failed};
use crate::formatting::{face_inserted, face_name};

const ID: &str = "text.insert";

/// Puts characters in a shape's text → `{page, id}`. The text obeys its lock, and a face the shape's format lock.
pub(super) fn insert_text(s: &mut Session, p: &Value) -> Result<Value> {
    let id = required_u32(p, "id", ID)?;
    let text = required_text(p, "text", ID)?;
    let (at, to) = range_of(p, ID)?;
    let face = optional_text(p, "font", ID)?.map(face_name).transpose().map_err(|e| e.into_engine(ID))?;
    let page = target_page(s, p, &[id], ID)?;
    // A shape with LockFormat takes no format, in the words of `text.format`.
    if face.is_some() {
        crate::cmd::protect::formattable(s, page, &[id], ID)?;
    }
    let holder = crate::cmd::container::text_shape(s, page, id);
    // A locked text takes no characters and gives none up, as `shape.set_text` and typing on the shape have it.
    if let Some(why) = crate::cmd::container::text_refusal(s, page, id, holder) {
        return Err(failed(ID, why));
    }
    s.edit_if("Insert text", |doc| {
        draw::note_typing();
        // The end of the text the shape shows: its own, or its master's when it holds none.
        let from = at.unwrap_or_else(|| draw::shown_text_view(doc, page, holder).map_or(0, |v| v.chars.chars().count()));
        let mut changed = draw::set_text_range(doc, page, holder, from, to.unwrap_or(from), text).map_err(|e| e.into_engine(ID))?;
        if let Some(face) = &face {
            changed |= face_inserted(doc, (page, holder), from, text, face).map_err(|e| e.into_engine(ID))?;
        }
        Ok(((), changed))
    })?;
    Ok(json!({"page": page, "id": id}))
}

/// The character places `at` and `to` as numbers of characters, each `None` when left out. `to` is given with `at` only, and is not before it.
pub(super) fn range_of(p: &Value, cmd: &str) -> Result<(Option<usize>, Option<usize>)> {
    let place = |key: &str| -> Result<Option<usize>> {
        optional_whole(p, key, cmd)?.map(|n| usize::try_from(n).map_err(|_| bad(cmd, format!("`{key}` is too large")))).transpose()
    };
    let (at, to) = (place("at")?, place("to")?);
    match (at, to) {
        (None, Some(_)) => Err(bad(cmd, "`to` is given with `at`")),
        (Some(at), Some(to)) if to < at => Err(bad(cmd, "`to` must not be before `at`")),
        _ => Ok((at, to)),
    }
}
