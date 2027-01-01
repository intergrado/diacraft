//! Several ranges of a shape's text replaced by one change, and formats given to the letters in the same change (`docs/commands/text.md`
//! "Several places at once").

use diacraft_doc::{Document, Resolver, ShapeRef, TextPart};

use crate::draw::hidden_letters::keep_typed_seen;
use crate::draw::links_follow::{after_a_range, holds_a_link};
use crate::draw::protect::{self, Lock};
use crate::draw::text_edit::{check_text, length_of, no_such_range, own_data, shown_parts, spliced, too_long, write_parts};
use crate::draw::text_end::TextEnd;
use crate::draw::{MAX_TEXT_CHARS, Problem, require_shape};
use crate::formatting::{TextFormat, format_text};

/// The most ranges one change takes, and the most formats.
pub const MAX_TEXT_EDITS: usize = 256;

/// The most characters that a change of several ranges goes over to say after each where the links of the text stand: those of the text, once for each range. The links of a text past it are placed once, by what
/// the text was before the change and is after it, as those of every other edit are.
const MOST_FOLLOWED_CHARS: usize = 1 << 22;

/// The characters `start..end` of the text as it is before the change, replaced by `text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// The format of the characters `start..end` of the text as it is after the change.
#[derive(Clone, Debug, PartialEq)]
pub struct RangeFormat {
    pub start: usize,
    pub end: usize,
    pub format: TextFormat,
}

/// Replaces each range of `edits` in the text of shape `id` on a page, each as [`crate::draw::set_text_range`] replaces one, and then formats each range of `formats` as `text.format` does. The ranges of
/// `edits` count the characters of the text before the change: they stand in order and do not overlap, two may touch, and two points may not stand at one place. Those of `formats` count the
/// characters of the text after it. At most [`MAX_TEXT_EDITS`] of each. A shape with `LockFormat` takes no formats. Whatever is refused, the document is as it was. → whether it changed.
pub fn apply_text_edits(doc: &mut Document, page: u32, id: u32, edits: &[TextEdit], formats: &[RangeFormat]) -> Result<bool, Problem> {
    check_count("edits", edits.len())?;
    check_count("formats", formats.len())?;
    for edit in edits {
        check_text(&edit.text)?;
    }
    let at = require_shape(doc, page, id)?;
    if !formats.is_empty() {
        refuse_locked(doc, page, id)?;
    }
    let was = doc.clone();
    let done = change(doc, page, id, &at, edits, formats);
    if done.is_err() {
        *doc = was;
    }
    done
}

/// Refuses a shape with `LockFormat` in the words of `text.format`.
pub(crate) fn refuse_locked(doc: &Document, page: u32, id: u32) -> Result<(), Problem> {
    let (_, passed) = protect::split_own(doc, page, &[id], Lock::Format)?;
    if passed.is_empty() { Ok(()) } else { Err(protect::refusal(&passed, "formatted")) }
}

fn check_count(key: &str, count: usize) -> Result<(), Problem> {
    if count > MAX_TEXT_EDITS {
        return Err(Problem::bad(format!("`{key}` takes at most {MAX_TEXT_EDITS} ranges")));
    }
    Ok(())
}

/// The characters first, then the formats, which count the characters of the text as it is then.
fn change(doc: &mut Document, page: u32, id: u32, at: &ShapeRef, edits: &[TextEdit], formats: &[RangeFormat]) -> Result<bool, Problem> {
    let mut changed = replace_ranges(doc, page, at, edits)?;
    for wanted in joined(formats) {
        changed |= format_text(doc, page, &[id], Some((wanted.start, wanted.end)), &wanted.format)? > 0;
    }
    Ok(changed)
}

/// Puts the ranges of `edits` into the text from the last to the first, so that each finds its characters where they were, and writes the text once. → whether there was anything to write.
fn replace_ranges(doc: &mut Document, page: u32, at: &ShapeRef, edits: &[TextEdit]) -> Result<bool, Problem> {
    let mut edits = edits.to_vec();
    let mut data = own_data(doc, at);
    let parts = {
        // The characters the shape shows: its own, or its master's when it holds none, which it then holds as its own with the changes made.
        // The ranges are of the words, and the mark at the end of the text stands behind them all the while.
        let ends = TextEnd::of(&shown_parts(doc, at));
        let total = length_of(&ends.words);
        for edit in &mut edits {
            (edit.start, edit.end) = (ends.place(edit.start), ends.place(edit.end));
        }
        check_ranges(edits.iter().map(|edit| (edit.start, edit.end, edit.text.chars().count())), total)?;
        let mut parts: Option<Vec<TextPart>> = None;
        let follows = edits.len() > 1 && edits.len().saturating_mul(total) <= MOST_FOLLOWED_CHARS && holds_a_link(&data);
        for edit in edits.iter().rev() {
            let was = parts.as_deref().unwrap_or(&ends.words);
            if let Some(next) = spliced(was, edit.start, edit.end, &edit.text) {
                if follows {
                    data = after_a_range(was, &next, data);
                }
                parts = Some(keep_typed_seen(&Resolver::new(doc), at, next, edit.start, edit.text.chars().count()));
            }
        }
        parts.map(|words| ends.around(words))
    };
    let Some(parts) = parts else { return Ok(false) };
    write_parts(doc, page, at, parts, data, &written_ranges(&edits))?;
    Ok(true)
}

/// The ranges that the text of each of `edits`, which stand in order, takes in the text as it is after all of them.
fn written_ranges(edits: &[TextEdit]) -> Vec<(usize, usize)> {
    let (mut added, mut taken) = (0_usize, 0_usize);
    let mut ranges = Vec::with_capacity(edits.len());
    for edit in edits {
        let start = edit.start.saturating_add(added).saturating_sub(taken);
        let count = edit.text.chars().count();
        ranges.push((start, start.saturating_add(count)));
        added = added.saturating_add(count);
        taken = taken.saturating_add(edit.end.saturating_sub(edit.start));
    }
    ranges
}

/// Whether the ranges of a change, each `(start, end, characters put in)`, are ranges of a text of `total` characters that stand in order and apart (two may touch, but two points may not stand at one
/// place), and leave a text no longer than a shape holds. What passes can be put in from the last to the first with every offset within the text as it is then.
fn check_ranges(ranges: impl IntoIterator<Item = (usize, usize, usize)>, total: usize) -> Result<(), Problem> {
    let (mut taken, mut added) = (0_usize, 0_usize);
    let mut before: Option<(usize, usize)> = None;
    for (start, end, count) in ranges {
        if start > end || end > total {
            return Err(no_such_range(start, end, total));
        }
        if let Some((from, to)) = before {
            if start < to {
                return Err(Problem::bad(format!("`edits` must stand in order and must not overlap: the range {start} to {end} starts before {to}")));
            }
            if from == to && start == end && start == from {
                return Err(Problem::bad(format!("`edits` has two points at {start}: give one, with the text of both")));
            }
        }
        taken = taken.saturating_add(end - start);
        added = added.saturating_add(count);
        before = Some((start, end));
    }
    if total.saturating_sub(taken).saturating_add(added) > MAX_TEXT_CHARS {
        return Err(too_long());
    }
    Ok(())
}

/// The formats with neighbours that say the same made one, so that characters that touch are one run.
fn joined(formats: &[RangeFormat]) -> Vec<RangeFormat> {
    let mut out: Vec<RangeFormat> = Vec::with_capacity(formats.len());
    for next in formats {
        match out.last_mut() {
            Some(last) if last.format == next.format && (last.start..=last.end).contains(&next.start) && next.start <= next.end => {
                last.end = last.end.max(next.end);
            }
            _ => out.push(next.clone()),
        }
    }
    out
}
