//! The face of characters that were just put in a text, given to the cell each of them reads.
//!
//! What was put in joins one run. Its characters are split by script into stretches, and each stretch whose cell does not already give the face is formatted as a range of
//! `text.format` is, so that the text around it keeps its own.

use diacraft_doc::{Document, Owner, ShapeRef, TextPart};
use diacraft_fonts::script::{FontSlot, slot_of};
use diacraft_render::with_face_reader;

use super::{TextFormat, format_text};
use crate::draw::{Problem, shown_parts};
use crate::formatting::face::query_fonts;

/// The most stretches of one slot that one call formats. Each splits runs, so the work grows with the square of their number.
const MAX_FACE_STRETCHES: usize = 256;

/// Characters that stand together and read one slot, counted in characters from the first one put in.
#[derive(Debug, PartialEq, Eq)]
struct Stretch {
    slot: FontSlot,
    start: usize,
    end: usize,
}

/// Gives `text`, which stands from character `from` in the text of shape `id` on page `page`, the face `face` (a name [`super::face_name`] checked): each of its
/// characters in the `Character` cell its script reads. A stretch whose cell gives this face already writes nothing. → whether anything was written.
pub(crate) fn face_inserted(doc: &mut Document, (page, id): (u32, u32), from: usize, text: &str, face: &str) -> Result<bool, Problem> {
    let stretches = stretches_of(text)?;
    if stretches.is_empty() {
        return Ok(false);
    }
    let given = slots_giving(doc, (page, id), from, face)?;
    let mut wrote = false;
    for stretch in stretches.iter().filter(|stretch| !given.contains(&stretch.slot)) {
        let range = (from.saturating_add(stretch.start), from.saturating_add(stretch.end));
        wrote |= format_text(doc, page, &[id], Some(range), &face_of(stretch.slot, face))? > 0;
    }
    Ok(wrote)
}

/// The stretches of `text`, in order.
fn stretches_of(text: &str) -> Result<Vec<Stretch>, Problem> {
    let mut stretches: Vec<Stretch> = Vec::new();
    for (at, c) in text.chars().enumerate() {
        let slot = slot_of(c);
        let end = at.saturating_add(1);
        match stretches.last_mut() {
            Some(last) if last.slot == slot => last.end = end,
            _ => {
                if stretches.len() >= MAX_FACE_STRETCHES {
                    return Err(Problem::bad(format!("`font` is given to at most {MAX_FACE_STRETCHES} stretches of one script in one call")));
                }
                stretches.push(Stretch { slot, start: at, end });
            }
        }
    }
    Ok(stretches)
}

/// The slots whose cells already give `face` to the run of the character `from`. A slot that names no face gives the default one, as the page draws it.
fn slots_giving(doc: &Document, (page, id): (u32, u32), from: usize, face: &str) -> Result<Vec<FontSlot>, Problem> {
    let at: ShapeRef = doc.find_shape(Owner::Page(page), id).ok_or_else(|| Problem::failed("the shape went away"))?;
    let run = run_of(&shown_parts(doc, &at), from);
    let default = query_fonts().default_family();
    Ok(with_face_reader(doc, |reader| {
        [FontSlot::Latin, FontSlot::Asian, FontSlot::Complex]
            .into_iter()
            .filter(|slot| reader.slot_font(&at, run, *slot).or_else(|| default.clone()).is_some_and(|name| name.eq_ignore_ascii_case(face)))
            .collect()
    }))
}

/// The `Character` row of the character `at` of `parts`: the one the last `cp` marker before it names, and row 0 before the first.
fn run_of(parts: &[TextPart], at: usize) -> u32 {
    let mut run = 0;
    let mut seen = 0_usize;
    for part in parts {
        match part {
            TextPart::Cp(ix) => run = *ix,
            TextPart::Chars(chars) => {
                seen = seen.saturating_add(chars.chars().count());
                if seen > at {
                    break;
                }
            }
            _ => {}
        }
    }
    run
}

/// What names `face` for the letters that read `slot`.
fn face_of(slot: FontSlot, face: &str) -> TextFormat {
    let name = Some(face.to_owned());
    match slot {
        FontSlot::Latin => TextFormat { font: name, ..TextFormat::default() },
        FontSlot::Asian => TextFormat { asian_font: name, ..TextFormat::default() },
        FontSlot::Complex => TextFormat { complex_font: name, ..TextFormat::default() },
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/text/put_face/tests.rs"]
mod tests;
