//! The formulas that a file for other programs has in the text block of a connector's label, those that the drawing has there, and how each is told.

use diacraft_doc::{Cell, FormulaSlot, Value};
use diacraft_formula::{BinaryOp, Expr, Formula, UnaryOp, parse};

use crate::draw::{OF_THE_LINES, OF_THE_WORDS, UPRIGHT};

/// The widths of a block that is as wide as its connector is long, in a frame that turns with the line.
const IN_A_TURNED_FRAME: [&str; 2] = ["Width*1", "Width"];

/// The widths of a block that is as wide as its connector is long, in any frame.
const IN_ANY_FRAME: [&str; 2] = ["SQRT(Width^2+Height^2)", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"];

/// The heights of a block that is as high as its connector.
const AS_HIGH_AS_THE_LINE: [&str; 2] = ["Height*1", "Height"];

/// The angle of a frame that turns with the line.
const TURNS_WITH_THE_LINE: &str = "ATAN2(EndY-BeginY,EndX-BeginX)";

/// How far two numbers of a cell may be apart and say the same.
pub(super) const SAME: f64 = 1.0e-9;

/// The most, in radians, that an upright label is off.
const LEVEL: f64 = 1.0e-7;

/// Whether a size of a block, said by the formula `text`, is right only in a frame that turns with the line; `None` for a formula that does not take the size of the connector.
pub(super) fn takes_the_line(text: &str) -> Option<bool> {
    let text = text.trim();
    if IN_A_TURNED_FRAME.contains(&text) || AS_HIGH_AS_THE_LINE.contains(&text) { Some(true) } else { IN_ANY_FRAME.contains(&text).then_some(false) }
}

/// Whether the formula `text` of an `Angle` turns the frame with the line.
pub(super) fn turns_with_the_line(text: &str) -> bool {
    text.trim() == TURNS_WITH_THE_LINE || same(&parse(text), TURNS_WITH_THE_LINE)
}

/// The width of a block whose words are wider than `most` inches: they are broken there.
pub(super) fn at_most(most: f64) -> String {
    format!("MIN({OF_THE_WORDS},{most} in)")
}

/// The turn of a block whose words lie at `heading` radians, counterclockwise, in the parent of its connector, however the connector lies.
pub(super) fn turn(heading: f64) -> String {
    if heading.abs() <= LEVEL { UPRIGHT.to_owned() } else { format!("IF(FlipX=FlipY,1,-1)*({} deg-Angle)", heading.to_degrees()) }
}

/// Whether two formulas say the same, however they are spelled.
fn same(formula: &Formula, text: &str) -> bool {
    matches!((&formula.ast, &parse(text).ast), (Ok(a), Ok(b)) if a == b)
}

/// The formula that the cell holds itself.
pub(super) fn formula_of(cell: &Cell) -> Option<&Formula> {
    match &cell.formula {
        FormulaSlot::Local(formula) => Some(formula),
        _ => None,
    }
}

/// The number that the cell holds with no formula.
pub(super) fn constant(cell: &Cell) -> Option<f64> {
    matches!(cell.formula, FormulaSlot::Absent).then(|| cell.value.as_ref().and_then(Value::number)).flatten().filter(|n| n.is_finite())
}

/// Whether the cell holds a size that a save writes: by the words, or the number `was`.
pub(super) fn is_a_size_of_ours(cell: &Cell, was: Option<f64>) -> bool {
    let Some(formula) = formula_of(cell) else {
        return constant(cell).zip(was).is_some_and(|(now, was)| (now - was).abs() <= SAME);
    };
    if same(formula, OF_THE_WORDS) || same(formula, OF_THE_LINES) {
        return true;
    }
    let Ok(Expr::Call(call)) = &formula.ast else { return false };
    match call.args.as_slice() {
        [Some(words), Some(Expr::Number(_))] => call.is("MIN") && parse(OF_THE_WORDS).ast.is_ok_and(|tree| tree == *words),
        _ => false,
    }
}

/// Whether the cell holds a turn that a save writes ([`turn`]).
pub(super) fn is_a_turn_of_ours(cell: &Cell) -> bool {
    let upright = parse(UPRIGHT);
    let (Some(Ok(tree)), Ok(ours)) = (formula_of(cell).map(|formula| &formula.ast), &upright.ast) else { return false };
    around_the_heading(tree).is_some_and(|sides| Some(sides) == around_the_heading(ours))
}

/// What stands on both sides of the number of a turn: the sign by the flips, and the angle that is taken off.
fn around_the_heading(tree: &Expr) -> Option<(&Expr, &Expr)> {
    let Expr::Binary(BinaryOp::Mul, sign, rest) = tree else { return None };
    let Expr::Binary(BinaryOp::Sub, heading, angle) = rest.as_ref() else { return None };
    // A heading below zero is a number with its sign before it.
    let heading = if let Expr::Unary(UnaryOp::Minus, below) = heading.as_ref() { below } else { heading };
    matches!(heading.as_ref(), Expr::Number(_)).then_some((sign, angle))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/across/line_words/form/tests.rs"]
mod tests;
