//! The words of a shape with a figure of its own, which Reverse Ends turns over whole: the block keeps its place in the frame and the words run on the page as they did.
//!
//! No pin of the block is written. `TxtAngle` takes the half turn of the frame back, where no formula works it out. A block that does not hang by its middle would then lie on the other
//! side of its pin, so its own pin is told from the other edge (`TxtWidth-(...)`), and told from its edge again by the next reversal. A block that is not turned in its frame keeps its
//! place there, and nothing of it is written.

mod block;
mod words_edit;

pub(super) use words_edit::WordsEdit;

use diacraft_doc::{Cell, CellAddr, CellEdit, FormulaSlot, SheetRef, Value};
use diacraft_formula::Expr;

use block::Block;

use super::{Ends, turned_angle};
use crate::draw::carried::SAME;
use crate::draw::label;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::text_block::block_number;
use crate::stencil::number_text;

/// How far a number may be from the one the master gives and be that one: an angle is kept in ten digits, twice.
const AS_GIVEN: f64 = 1.0e-8;

/// How far the middle of a block may be from its place and be on it, as a share of the lengths it is worked out from.
const ON_PLACE: f64 = 1.0e-6;

/// The two cells of the block's own pin, each with the size it is measured along.
const LOCAL_PINS: [(&str, &str); 2] = [("TxtLocPinX", "TxtWidth"), ("TxtLocPinY", "TxtHeight")];

/// The words of a shape as they were before the reversal: where the middle of their block is in the shape's frame, and `TxtAngle`.
pub(super) struct OwnWords {
    middle: P,
    angle: f64,
}

impl OwnWords {
    /// The words of the shape of `ends`, as they are before anything is written.
    pub(super) fn read(reader: &Reader<'_>, ends: &Ends) -> OwnWords {
        let block = Block::read(reader, &ends.sheet, &ends.pose, reader.group_flips(&ends.at));
        let angle = block_number(reader, &ends.sheet, "TxtAngle");
        OwnWords { middle: block.middle(block.own_pin, angle), angle }
    }

    /// The edits that keep the words as they were in the frame that the shape has now. `ends` is the shape as it was.
    pub(super) fn edits(&self, reader: &Reader<'_>, ends: &Ends) -> Vec<WordsEdit> {
        let pose = reader.pose(&ends.sheet);
        let angle = label::wrapped(turned_angle(&ends.pose, self.angle, &pose));
        let turned = label::wrapped(block_number(reader, &ends.sheet, "TxtAngle") - angle).abs() > SAME;
        if !angle.is_finite() || !turned || is_worked_out(reader, &ends.sheet, "TxtAngle") {
            return Vec::new();
        }
        let given = given_cell(reader, ends, "TxtAngle", |cell| cell.is_none_or(|cell| !works_out(cell)));
        let back = given.is_some_and(|given| label::wrapped(given - angle).abs() < AS_GIVEN);
        let mut out = vec![if back { WordsEdit::GiveBack(CellAddr::direct("TxtAngle")) } else { WordsEdit::number("TxtAngle", angle) }];
        let block = Block::read(reader, &ends.sheet, &pose, reader.group_flips(&ends.at));
        let (held, other) = (block.own_pin, (block.size.0 - block.own_pin.0, block.size.1 - block.own_pin.1));
        // The own pin as it is, from the other edge on both axes, and on one of them: the first that brings the middle to its place.
        let near = ON_PLACE * [block.size.0, block.size.1, self.middle.0, self.middle.1].iter().fold(1.0, |most: f64, length| most.max(length.abs()));
        let on_place = |pin: &P| {
            let at = block.middle(*pin, angle);
            (at.0 - self.middle.0).abs() < near && (at.1 - self.middle.1).abs() < near
        };
        let there = [held, other, (other.0, held.1), (held.0, other.1)].into_iter().find(on_place);
        if let Some(there) = there {
            for ((name, size), (now, then)) in LOCAL_PINS.into_iter().zip([(held.0, there.0), (held.1, there.1)]) {
                if (now - then).abs() > SAME {
                    out.extend(from_the_other_edge(reader, ends, name, size, then));
                }
            }
        }
        out
    }
}

/// The formula `source` of a block's own pin, a distance from one edge, told from the other edge of the block's `size`. Told from the other edge again it is the formula that was there.
fn from_other_edge(source: &str, size: &str) -> String {
    let inner = source.strip_prefix(size).and_then(|rest| rest.strip_prefix("-(")).and_then(|rest| rest.strip_suffix(')'));
    match inner {
        Some(inner) if diacraft_formula::parse(inner).ast.is_ok() => inner.to_owned(),
        _ => format!("{size}-({source})"),
    }
}

/// The edit that tells the own pin `name` of the block from the other edge of its `size`, where it is `there`.
fn from_the_other_edge(reader: &Reader<'_>, ends: &Ends, name: &str, size: &str, there: f64) -> Option<WordsEdit> {
    let found = reader.resolver().resolve(&ends.sheet, &CellAddr::direct(name))?;
    let cell = found.formula.cell?;
    if cell.is_guarded() {
        return None;
    }
    let source = match cell.formula.text() {
        Some(text) => text.to_owned(),
        None => format!("{} in", number_text(block_number(reader, &ends.sheet, name))),
    };
    let told = from_other_edge(&source, size);
    let formula = diacraft_formula::parse(&told);
    let literal = formula.ast.as_ref().is_ok_and(is_literal);
    let given = given_cell(reader, ends, name, |cell| match cell.and_then(|cell| cell.formula.text()) {
        Some(text) => text == told,
        None => literal,
    });
    if given.is_some_and(|given| !literal || (given - there).abs() < AS_GIVEN) {
        return Some(WordsEdit::GiveBack(CellAddr::direct(name)));
    }
    if literal {
        return Some(WordsEdit::number(name, there));
    }
    Some(WordsEdit::cell(name, CellEdit::Formula { formula: formula.into(), value: Some(Value::from_text(&number_text(there))) }))
}

/// The number the master of the shape gives its cell `name`, or the format where there is no master, when the shape holds the cell itself and `fits` takes the cell of the master (none for
/// one that no sheet holds).
fn given_cell(reader: &Reader<'_>, ends: &Ends, name: &str, fits: impl Fn(Option<&Cell>) -> bool) -> Option<f64> {
    let addr = CellAddr::direct(name);
    if !reader.doc().shape(&ends.at)?.sheet.cells.contains_key(&addr.cell) {
        return None;
    }
    let Some(step) = reader.resolver().master_step(&ends.at).ok().flatten() else { return fits(None).then_some(0.0) };
    let master = SheetRef::Shape(step.shape);
    let found = reader.resolver().resolve(&master, &addr);
    fits(found.as_ref().and_then(|found| found.formula.cell)).then(|| block_number(reader, &master, name))
}

/// Whether a formula works out the cell `name` of `sheet`: any but a number written as one.
fn is_worked_out(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader.resolver().resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell).is_some_and(works_out)
}

fn works_out(cell: &Cell) -> bool {
    matches!(&cell.formula, FormulaSlot::Local(formula) if !formula.ast.as_ref().is_ok_and(is_literal))
}

/// Whether a formula is a number, signed or not, with or without a unit.
fn is_literal(expr: &Expr) -> bool {
    match expr {
        Expr::Number(_) => true,
        Expr::Unary(_, inner) | Expr::Percent(inner) => matches!(**inner, Expr::Number(_)),
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/reverse/own_words/tests.rs"]
mod tests;
