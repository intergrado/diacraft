//! `shape.set_text`: a shape's text, a range of it or several ranges of it replaced, and formats given to its characters, as one step.

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::format::{entry_of, paragraph_formats_of, range_formats_of, range_list_of};
use crate::cmd::params::{known_keys, optional_range, target_page};
use crate::cmd::{required_text, required_u32};
use crate::draw::{self, Problem, RangeFormat, TextEdit};
use crate::error::{Result, bad, failed};
use crate::undo_label;

/// What the call does to the characters.
enum Change<'a> {
    /// The whole text, or the range of it.
    Text { text: &'a str, range: Option<(usize, usize)> },
    /// Each range of the text as it was.
    Edits(Vec<TextEdit>),
}

impl Change<'_> {
    /// Whether the call writes characters: a text or a range of it, or at least one range of `edits`. A call of `formats` alone writes none.
    fn writes_text(&self) -> bool {
        !matches!(self, Change::Edits(edits) if edits.is_empty())
    }
}

/// Replaces a shape's text, the characters `start` to `end` of it, or each range of `edits`, keeping its runs and fields, and formats the ranges of `formats` → `{page, id}`. Text that is the text the
/// shape already has changes nothing and is no undo step. A locked text (`LockTextEdit`) refuses a change of its characters, as typing on the shape does.
pub(super) fn set_text(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.set_text";
    let id = required_u32(p, "id", ID)?;
    let change = change_of(p, ID)?;
    let formats = range_formats_of(p, ID)?;
    let paragraphs = paragraph_formats_of(p, ID)?;
    let page = target_page(s, p, &[id], ID)?;
    // A shape with LockFormat takes no format, in the words of `text.format`.
    if !formats.is_empty() || !paragraphs.is_empty() {
        super::protect::formattable(s, page, &[id], ID)?;
    }
    let holder = crate::cmd::container::text_shape(s, page, id);
    // A program obeys the text's lock as a person does. The formats of letters are not the lock's to bar (`LockFormat`).
    if change.writes_text()
        && let Some(why) = crate::cmd::container::text_refusal(s, page, id, holder)
    {
        return Err(failed(ID, why));
    }
    s.edit_if(undo_label::SET_TEXT, |doc| {
        draw::note_typing();
        let (mut changed, wall) = make(doc, (page, holder), &change, &formats).map_err(|problem| problem.into_engine(ID))?;
        if !paragraphs.is_empty() {
            changed |= draw::apply_text_edits(doc, page, holder, &[], &paragraphs).map_err(|problem| problem.into_engine(ID))?;
        }
        let out = if wall { json!({ "page": page, "id": id, "wall_length": true }) } else { json!({ "page": page, "id": id }) };
        Ok((out, changed))
    })
}

fn change_of<'a>(p: &'a Value, cmd: &str) -> Result<Change<'a>> {
    let Some(list) = range_list_of(p, "edits", cmd)? else {
        let text = required_text(p, "text", cmd)?;
        return Ok(Change::Text { text, range: optional_range(p, cmd)? });
    };
    if ["text", "start", "end"].iter().any(|key| !matches!(p.get(*key), None | Some(Value::Null))) {
        return Err(bad(cmd, "`edits` is not given with `text`, `start` or `end`"));
    }
    list.iter().map(|entry| edit_of(entry, cmd)).collect::<Result<Vec<_>>>().map(Change::Edits)
}

fn edit_of(entry: &Value, cmd: &str) -> Result<TextEdit> {
    let (map, start, end) = entry_of(entry, "edits", cmd)?;
    known_keys(map, &["start", "end", "text"], "an entry of `edits`", "it takes start, end and text", cmd)?;
    Ok(TextEdit { start, end, text: required_text(entry, "text", cmd)?.to_owned() })
}

/// Makes the change on the shape that holds the words, and then the formats. → whether anything is to change, and whether the text gave a wall its length.
fn make(doc: &mut Document, (page, holder): (u32, u32), change: &Change<'_>, formats: &[RangeFormat]) -> std::result::Result<(bool, bool), Problem> {
    let (text, range) = match change {
        Change::Edits(edits) => return Ok((draw::apply_text_edits(doc, page, holder, edits, formats)?, false)),
        Change::Text { text, range } => (*text, *range),
    };
    // A length typed into a dimension tied to a wall gives the wall that length, and the dimension shows it.
    let wall = range.is_none() && draw::floorplan::typed_length(doc, page, holder, text)?;
    let mut changed = wall
        || match range {
            Some((start, end)) => draw::set_text_range(doc, page, holder, start, end, text)?,
            None => draw::set_text(doc, page, holder, text)?,
        };
    if !formats.is_empty() {
        changed |= draw::apply_text_edits(doc, page, holder, &[], formats)?;
    }
    Ok((changed, wall))
}
