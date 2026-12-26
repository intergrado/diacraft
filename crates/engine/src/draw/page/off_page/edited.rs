//! The shapes of pairs whose text a step changed, each with the text it shows now.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Lookup, Owner, RowKey, Shape, ShapeRef, SheetRef, TextPart, Value};
use diacraft_formula::Expr;

use super::twin::may_be_paired;
use crate::draw::sheet::changed_pages;
use crate::draw::text_edit::{displayed, shown_parts_with};
use crate::draw::worked::Worked;
use crate::draw::{fields, page_index};

/// A shape whose text a step changed.
#[derive(Clone, Debug)]
pub(super) struct Edited {
    pub(super) page: u32,
    pub(super) id: u32,
    pub(super) at: ShapeRef,
    /// The characters it shows now, each field as its result.
    pub(super) text: String,
}

/// What stands in a text one after the other, the markers left out.
#[derive(Debug, PartialEq, Eq)]
enum Piece<'a> {
    Chars(String),
    /// The row of a field, and what it shows.
    Field(u32, &'a str),
}

impl Edited {
    /// Its page and its `ID`.
    pub(super) fn key(&self) -> (u32, u32) {
        (self.page, self.id)
    }
}

/// The shapes that hold a row of a pair and show another text in the drawing that `worked` reads than in `before`, in the order of the pages and on one page by `ID`. **What the step did not copy
/// is passed over**, so a drawing with no such row costs the reading of the rows of the shapes the step changed. A shape the step made is none of them: its text is the command's that made it.
pub(super) fn edited(before: &Document, worked: &Worked<'_>) -> Vec<Edited> {
    let doc = worked.document();
    let earlier = Worked::new(before);
    let mut out = Vec::new();
    for page in changed_pages(before, doc) {
        let first = out.len();
        fields::each_changed_shape(before, doc, page, &mut |path, was, now| {
            if now.del || was.del || !may_be_paired(now) || !may_show_another_text(was, now) {
                return;
            }
            let at = ShapeRef { owner: Owner::Page(page), path: path.to_vec() };
            let shown = shown_parts_with(worked, &at);
            let shown_before = match &was.text {
                Some(text) => Cow::Borrowed(text.parts.as_slice()),
                None => page_index::find_shape(before, page, was.id).map_or(Cow::Borrowed(&[][..]), |at| shown_parts_with(&earlier, &at)),
            };
            if is_edit(&shown_before, &shown, |ix| changes_alone(worked, &at, (was, now), ix)) {
                out.push(Edited { page, id: now.id, text: displayed(&shown), at });
            }
        });
        if let Some(on_page) = out.get_mut(first..) {
            on_page.sort_by_key(|edited| edited.id);
        }
    }
    out
}

/// Whether the shape can show another text than it did: its own text is another allocation, or it has none and shows its master's, whose fields read the shape's cells.
fn may_show_another_text(was: &Shape, now: &Shape) -> bool {
    match (&was.text, &now.text) {
        (Some(was), Some(now)) => !Arc::ptr_eq(was, now),
        (None, None) => !Arc::ptr_eq(&was.sheet, &now.sheet),
        _ => true,
    }
}

/// Whether what a text shows was changed by an edit: other characters, or a field put in, taken out or with another result, unless each result that is another one is of a field that
/// `changes_alone`.
fn is_edit(was: &[TextPart], now: &[TextPart], changes_alone: impl Fn(u32) -> bool) -> bool {
    if displayed(was) == displayed(now) {
        return false;
    }
    let (was, now) = (pieces(was), pieces(now));
    was.len() != now.len()
        || was.iter().zip(&now).any(|(was, now)| match (was, now) {
            (Piece::Chars(was), Piece::Chars(now)) => was != now,
            (Piece::Field(was_ix, was), Piece::Field(ix, now)) => was_ix != ix || (was != now && !changes_alone(*ix)),
            _ => true,
        })
}

/// The pieces of a text, the characters on both sides of a marker as one.
fn pieces(parts: &[TextPart]) -> Vec<Piece<'_>> {
    let mut out: Vec<Piece<'_>> = Vec::new();
    for part in parts {
        match part {
            TextPart::Chars(chars) if chars.is_empty() => {}
            TextPart::Chars(chars) => match out.last_mut() {
                Some(Piece::Chars(before)) => before.push_str(chars),
                _ => out.push(Piece::Chars(chars.to_string())),
            },
            TextPart::Fld { ix, text } => out.push(Piece::Field(*ix, text)),
            _ => {}
        }
    }
    out
}

/// Whether the result of the field in row `ix` can be another one with no edit of the shape: the step left the row's formula and format as they were, and the formula reads no cell (the date, the
/// name of the page, the count of the pages). A field that reads a cell shows what an edit gave that cell.
fn changes_alone(worked: &Worked<'_>, at: &ShapeRef, (was, now): (&Shape, &Shape), ix: u32) -> bool {
    let address = |cell: &str| CellAddr::in_row("Field", None, RowKey::Ix(ix), cell);
    let (value, format) = (address("Value"), address("Format"));
    if entered(was, &value) != entered(now, &value) || entered(was, &format) != entered(now, &format) {
        return false;
    }
    let found = worked.resolver().resolve(&SheetRef::Shape(at.clone()), &value);
    found.and_then(|found| found.formula.cell).is_some_and(|cell| match &cell.formula {
        FormulaSlot::Local(formula) => formula.ast.as_ref().is_ok_and(|formula| !reads_a_cell(formula)),
        _ => false,
    })
}

/// What was entered in the shape's own cell at `addr`: its formula, or its value where it has none.
fn entered<'a>(shape: &'a Shape, addr: &CellAddr) -> Option<(&'a FormulaSlot, Option<&'a Value>)> {
    match shape.sheet.lookup(addr) {
        Lookup::Found(cell) => {
            let constant = !matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit);
            Some((&cell.formula, cell.value.as_ref().filter(|_| constant)))
        }
        _ => None,
    }
}

/// Whether a reference to a cell is anywhere in the formula.
fn reads_a_cell(formula: &Expr) -> bool {
    let mut stack = vec![formula];
    while let Some(expr) = stack.pop() {
        match expr {
            Expr::Ref(_) => return true,
            Expr::Unary(_, inner) | Expr::Percent(inner) => stack.push(inner),
            Expr::Binary(_, left, right) => stack.extend([left.as_ref(), right.as_ref()]),
            // A call on another sheet reads that sheet.
            Expr::Call(call) if !call.qualifiers.is_empty() => return true,
            Expr::Call(call) => stack.extend(call.args.iter().flatten()),
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/off_page/edited/tests.rs"]
mod tests;
