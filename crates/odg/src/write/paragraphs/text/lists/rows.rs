//! What of a line's `Paragraph` row is the list's it stands in, and what is the paragraph's own.
//!
//! The mark, its face and its size are the list's. Where the level places its label by widths, the left and the first-line indent are the paragraph's, whose margin and indent add to the widths
//! (`label_widths`), and the gap after the mark is the level's. Where it places it by its label alignment, they are the list's where the level states them, and else the paragraph's. The rest of the row is the
//! paragraph's.

use std::rc::Rc;

use super::new_list::NewList;
use super::place::LabelPlace;
use crate::read::values::label_widths::{Widths, lines_of};
use crate::read::values::names::Ns;
use crate::write::paragraphs::runs::{ListSpec, Part, Props, View};
use crate::write::styling::stylemap::{Op, Val};

/// Which of the indents of its lines the label alignment of a level states.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::write::paragraphs::text) struct Indents {
    pub(in crate::write::paragraphs::text) left: bool,
    pub(in crate::write::paragraphs::text) first: bool,
}

/// The rows of a line as the style of its paragraph says them: what it was in the file and what it is now, and the list the save makes round it where it stands.
pub(in crate::write::paragraphs::text) struct LineRows {
    pub(in crate::write::paragraphs::text) was: Props,
    pub(in crate::write::paragraphs::text) now: Option<Props>,
    pub(in crate::write::paragraphs::text) wrap: Option<Rc<NewList>>,
}

impl LineRows {
    /// The rows of the paragraphs `old`, under a level that places its label as `was`, and `new`, under one that places it as `now`.
    pub(in crate::write::paragraphs::text) fn of<W: Into<LabelPlace>, N: Into<LabelPlace>>(
        (old, was): (&View, W),
        (new, now): (&View, N),
    ) -> LineRows {
        let now = now.into();
        LineRows {
            was: old.pp.as_deref().map_or_else(Props::nothing, |row| paragraph_part(row, was)),
            now: new.pp.as_deref().map(|row| paragraph_part(row, now)),
            wrap: None,
        }
    }
}

/// Whether two rows say the same of the list a line stands in: neither has a bullet, or both have the same one with the same of what `place` leaves to the list.
pub(in crate::write::paragraphs::text) fn list_part_same(old: Option<&Props>, new: Option<&Props>, place: impl Into<LabelPlace>) -> bool {
    let place = place.into();
    let list = |row: Option<&Props>| row.and_then(|row| row.list.as_ref()).map(|spec| stated(spec, place));
    list(old) == list(new)
}

/// What the row of a line says of its list, whose level places its label as `place`: the bullet, and what of its indents and gap is the level's.
pub(in crate::write::paragraphs::text) fn stated(spec: &ListSpec, place: impl Into<LabelPlace>) -> ListSpec {
    match place.into() {
        LabelPlace::Aligned(level) => {
            ListSpec { ind_left: spec.ind_left.filter(|_| level.left), ind_first: spec.ind_first.filter(|_| level.first), gap: None, ..spec.clone() }
        }
        LabelPlace::Widths(widths) => {
            let lines = lines_of(spec.ind_left, spec.ind_first, spec.gap);
            ListSpec { ind_left: None, ind_first: None, gap: (!widths.serves(lines)).then_some(lines.gap), ..spec.clone() }
        }
    }
}

/// The row `row` as the style of its paragraph says it, under a level that places its label as `place`: a row with a bullet writes what the level leaves to the paragraph, and holds none of what it
/// states. The key tells the row from itself under another level.
pub(in crate::write::paragraphs::text) fn paragraph_part(row: &Props, place: impl Into<LabelPlace>) -> Props {
    let Some(spec) = &row.list else {
        return Props {
            key: row.key.clone(),
            ops: row.ops.clone(),
            faces: row.faces.clone(),
            bullet: false,
            list: None,
            parts: row.parts.clone(),
            stops: row.stops.clone(),
        };
    };
    match place.into() {
        LabelPlace::Aligned(level) => {
            let own = |part: &Part, local: &'static str, held: bool, value: Option<f64>| {
                let ops = value.map(|inches| indent_op(local, inches)).into_iter().collect();
                (!held).then(|| Part { ops, ..part.clone() })
            };
            let parts = row
                .parts
                .iter()
                .filter_map(|part| match part.id {
                    "IndLeft" => own(part, "margin-left", level.left, spec.ind_left),
                    "IndFirst" => own(part, "text-indent", level.first, spec.ind_first),
                    _ => Some(part.clone()),
                })
                .collect();
            made(row, format!("{}@{}{}", row.key, u8::from(level.left), u8::from(level.first)), parts)
        }
        LabelPlace::Widths(widths) => under_widths(row, spec, widths),
    }
}

/// The row `row`, a list's, under a level of widths `widths`: the paragraph's margin where the row has a left indent or the margin is not 0, and its first-line indent, which holds the gap.
fn under_widths(row: &Props, spec: &ListSpec, widths: Widths) -> Props {
    let (margin, indent) = widths.paragraph(lines_of(spec.ind_left, spec.ind_first, spec.gap));
    let margin = (spec.ind_left.is_some() || margin != 0.0).then_some(margin);
    let mut parts: Vec<Part> = row.parts.iter().filter(|part| !matches!(part.id, "IndLeft" | "IndFirst")).cloned().collect();
    parts.extend(margin.map(|inches| indent_part("IndLeft", "margin-left", inches)));
    parts.push(indent_part("IndFirst", "text-indent", indent));
    made(row, format!("{}@w{margin:?},{indent}", row.key), parts)
}

/// A list's row `row` with the parts `parts` and the key `key`.
fn made(row: &Props, key: String, parts: Vec<Part>) -> Props {
    let ops = parts.iter().flat_map(|part| part.ops.iter().cloned()).collect();
    Props { key, ops, faces: row.faces.clone(), bullet: true, list: row.list.clone(), parts, stops: row.stops.clone() }
}

fn indent_part(id: &'static str, local: &'static str, inches: f64) -> Part {
    Part { id, sig: inches.to_string(), ops: vec![indent_op(local, inches)], faces: Vec::new() }
}

fn indent_op(local: &'static str, inches: f64) -> Op {
    Op { prop: 1, ns: Ns::Fo, local, val: Val::Length(inches) }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/lists/rows/tests.rs"]
mod tests;
