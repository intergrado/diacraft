//! What of a line's `Paragraph` row is the list's it stands in, and what is the paragraph's own.
//!
//! The mark, its face and its size are the list's. The left and the first-line indent are the list's where its level states them (`style:list-level-label-alignment`), and else the paragraph's:
//! a paragraph's margin adds to the space a level states before its label (ODF 1.4 Part 3 §20.435). The rest of the row is the paragraph's.

use std::rc::Rc;

use super::new_list::NewList;
use crate::read::values::names::Ns;
use crate::write::paragraphs::runs::{ListSpec, Part, Props, View};
use crate::write::styling::stylemap::{Op, Val};

/// Which of the indents of its lines the level of a list states.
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
    /// The rows of the paragraphs `old`, under a level that states `was`, and `new`, under one that states `now`.
    pub(in crate::write::paragraphs::text) fn of((old, was): (&View, Indents), (new, now): (&View, Indents)) -> LineRows {
        LineRows {
            was: old.pp.as_deref().map_or_else(Props::nothing, |row| paragraph_part(row, was)),
            now: new.pp.as_deref().map(|row| paragraph_part(row, now)),
            wrap: None,
        }
    }
}

/// Whether two rows say the same of the list a line stands in: neither has a bullet, or both have the same one with the same of the indents that `level` states.
pub(in crate::write::paragraphs::text) fn list_part_same(old: Option<&Props>, new: Option<&Props>, level: Indents) -> bool {
    let list = |row: Option<&Props>| row.and_then(|row| row.list.as_ref()).map(|spec| stated(spec, level));
    list(old) == list(new)
}

/// What the row of a line says of its list, whose level states `level`: the bullet, and the indents that are the level's.
pub(in crate::write::paragraphs::text) fn stated(spec: &ListSpec, level: Indents) -> ListSpec {
    ListSpec { ind_left: spec.ind_left.filter(|_| level.left), ind_first: spec.ind_first.filter(|_| level.first), ..spec.clone() }
}

/// The row `row` as the style of its paragraph says it, under a level that states `level`: a row with a bullet writes the indents that the level leaves to the paragraph, and holds none that it
/// states. The key tells the row from itself under another level.
pub(in crate::write::paragraphs::text) fn paragraph_part(row: &Props, level: Indents) -> Props {
    let Some(spec) = &row.list else {
        return Props { key: row.key.clone(), ops: row.ops.clone(), faces: row.faces.clone(), bullet: false, list: None, parts: row.parts.clone() };
    };
    let own = |part: &Part, local: &'static str, held: bool, value: Option<f64>| {
        let ops = value.map(|inches| Op { prop: 1, ns: Ns::Fo, local, val: Val::Length(inches) }).into_iter().collect();
        (!held).then(|| Part { ops, ..part.clone() })
    };
    let parts: Vec<Part> = row
        .parts
        .iter()
        .filter_map(|part| match part.id {
            "IndLeft" => own(part, "margin-left", level.left, spec.ind_left),
            "IndFirst" => own(part, "text-indent", level.first, spec.ind_first),
            _ => Some(part.clone()),
        })
        .collect();
    let ops = parts.iter().flat_map(|part| part.ops.iter().cloned()).collect();
    let key = format!("{}@{}{}", row.key, u8::from(level.left), u8::from(level.first));
    Props { key, ops, faces: row.faces.clone(), bullet: true, list: row.list.clone(), parts }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/lists/rows/tests.rs"]
mod tests;
