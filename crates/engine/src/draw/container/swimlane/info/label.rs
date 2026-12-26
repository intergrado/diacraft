//! The label of a lane or a phase: the words of its heading, wherever they stand.
//!
//! A part DiaCraft made is a single shape that holds its label itself. In a file of another program a part is a group, and its label stands in the
//! member marked as the heading, `User.msvStructureType` `Heading`. A member with no text of its own
//! shows its master's.

use diacraft_doc::{Shape, ShapeRef, SheetRef, Text, TextPart};

use crate::draw::Problem;
use crate::draw::container::page::{Page, categories_of};
use crate::draw::text_edit::master_text;

/// The most characters of a label that `swimlane.info` tells.
const MAX_LABEL_CHARS: usize = 256;

/// The most parts of a label's text that are walked: a part that is no characters (a field, a marker, a line of formatting) is walked for a step like any other, and a text of a million of
/// them is read as far as this and no further.
const MAX_LABEL_PARTS: usize = 1_024;

/// The most members of a lane or a phase that are asked whether they are its heading, at any depth.
const MAX_MEMBERS: usize = 256;

/// The row that says what a shape is in a structure, and what it says of a heading.
const STRUCTURE_ROW: &str = "msvStructureType";
const HEADING: &str = "Heading";

/// The first [`MAX_LABEL_CHARS`] characters of the label of the lane or the phase `id`: the text of its heading member, else its own, read from the shape itself (a search of the page for each of
/// many lanes would cost their product, and a text of a hundred thousand characters is not copied for each).
pub(in crate::draw::container) fn label_of(p: &Page<'_>, id: u32) -> Result<String, Problem> {
    p.work.charge(4)?;
    let Some(at) = p.shape_ref(id) else { return Ok(String::new()) };
    let Some(shape) = p.doc.shape(&at) else { return Ok(String::new()) };
    match heading_text(p, &at, shape)? {
        Some(text) => words_of(p, text),
        None => shape.text.as_deref().map_or(Ok(String::new()), |text| words_of(p, text)),
    }
}

/// The text of the member of the shape at `at` that is marked as its heading: its own, else its master's. `None` when no member is, or it shows no text. Each member asked is charged.
fn heading_text<'a>(p: &Page<'a>, at: &ShapeRef, shape: &'a Shape) -> Result<Option<&'a Text>, Problem> {
    let mut left: Vec<(ShapeRef, &Shape)> = members_of(at, shape);
    let mut asked = 0_usize;
    while let Some((at, member)) = left.pop() {
        asked = asked.saturating_add(1);
        if asked > MAX_MEMBERS {
            break;
        }
        p.work.charge(4)?;
        if member.del {
            continue;
        }
        // (The row's bytes are charged too: a file may hold a text of any length there.)
        let kind = categories_of(&p.reader, &p.work, &SheetRef::Shape(at.clone()), STRUCTURE_ROW)?;
        if kind.first().is_some_and(|word| word.eq_ignore_ascii_case(HEADING)) {
            return Ok(member.text.as_deref().or_else(|| master_text(p.reader.resolver(), &at)));
        }
        left.extend(members_of(&at, member));
    }
    Ok(None)
}

/// The members of the shape at `at` and where each is, the last one first, so that they are taken from the end in their order; no more than are asked.
fn members_of<'a>(at: &ShapeRef, shape: &'a Shape) -> Vec<(ShapeRef, &'a Shape)> {
    let mut out: Vec<(ShapeRef, &Shape)> = shape
        .children
        .iter()
        .take(MAX_MEMBERS)
        .zip(0_u32..)
        .map(|(member, place)| (ShapeRef { owner: at.owner, path: at.path.iter().copied().chain([place]).collect() }, &**member))
        .collect();
    out.reverse();
    out
}

/// The first [`MAX_LABEL_CHARS`] characters of `text`. **A step of the command's budget for each part of the text that is walked**, whatever the part is, charged before the part is looked at;
/// the walk ends at [`MAX_LABEL_PARTS`] parts, or when the characters are enough, before the next part of any kind is visited.
fn words_of(p: &Page<'_>, text: &Text) -> Result<String, Problem> {
    let mut out = String::new();
    let mut left = MAX_LABEL_CHARS;
    for part in text.parts.iter().take(MAX_LABEL_PARTS) {
        if left == 0 {
            break;
        }
        p.work.charge(1)?;
        if let TextPart::Chars(chars) = part {
            let before = out.len();
            out.extend(chars.chars().take(left));
            left = left.saturating_sub(out.get(before..).map_or(0, |added| added.chars().count()));
        }
    }
    Ok(out)
}
