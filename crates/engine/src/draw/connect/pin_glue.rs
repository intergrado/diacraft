//! A shape glued by its pin to a connection point of another shape (form (c)): it follows the point, and its angle stays its own.
//!
//! Such glue is in the formulas of the pin alone. No `Connect` row is written for it, and the record that a check and a move read is worked out from the formulas
//! ([`diacraft_doc::formula_glue`]).

use diacraft_doc::formula_glue::pin_point;
use diacraft_doc::{Cell, FormulaSlot, Shape};
use diacraft_formula::{BinaryOp, Expr, UnaryOp};

use crate::draw::route::P;
use crate::stencil::{length_formula, number_text};

/// The glue of a pin to a connection point, and its distance from it: none for the envelope of a message flow, which stands on the point, and some for an event on the outline of an activity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PinGlue {
    /// The `ID` of the shape that has the point.
    pub(crate) target: u32,
    /// The place of the point's row, from 0.
    pub(crate) index: u32,
    /// How far the pin is from the point, in the frame of the parent of the glued shape: a length, whatever the size of the target, in the directions of the page.
    pub(crate) off: P,
}

impl PinGlue {
    /// The glue that the pin of `shape` holds in its own formulas; `None` for a pin that is not glued, and for one whose distance is more than one number.
    pub(crate) fn of(shape: &Shape) -> Option<PinGlue> {
        let (target, row) = pin_point(shape)?;
        let off = |name: &str| distance_of(&shape.sheet.cell(name)?.formula);
        Some(PinGlue { target, index: row.checked_sub(1)?, off: (off("PinX")?, off("PinY")?) })
    }

    /// `PinX` and `PinY` of a shape that is glued so, whose pin is at `at` then.
    pub(crate) fn cells(&self, at: P) -> [(&'static str, Cell); 2] {
        let (target, n) = (self.target, u64::from(self.index) + 1);
        let point = format!("LOCTOPAR(PNT(Sheet.{target}!Connections.X{n},Sheet.{target}!Connections.Y{n}),Sheet.{target}!EventXFMod,EventXFMod)");
        [("PinX", "PNTX", self.off.0, at.0), ("PinY", "PNTY", self.off.1, at.1)]
            .map(|(cell, pick, off, value)| (cell, length_formula(&format!("{pick}({point}){}", distance(off)), value)))
    }
}

/// A distance as the end of the formula, in inches on a page of any unit: always a plus and the number with its own sign, `+0.2DL`, `+-0.3DL` and `+0DL`. The reference application counts no other form as
/// glue: neither `-0.3DL` nor `+(-0.3DL)`.
fn distance(off: f64) -> String {
    format!("+{}DL", number_text(off))
}

/// The distance at the end of the formula of a pin that is glued, 0 where it has none; `None` where more than one number stands there.
fn distance_of(formula: &FormulaSlot) -> Option<f64> {
    let FormulaSlot::Local(formula) = formula else { return None };
    let (op, off) = match formula.ast.as_ref().ok()? {
        Expr::Call(_) => return Some(0.0),
        Expr::Binary(op, point, off) if matches!(**point, Expr::Call(_)) => (op, off),
        _ => return None,
    };
    let off = match &**off {
        Expr::Number(off) => off.quantity()?.stored,
        Expr::Unary(UnaryOp::Minus, off) => match &**off {
            Expr::Number(off) => -off.quantity()?.stored,
            _ => return None,
        },
        _ => return None,
    };
    match op {
        BinaryOp::Add => Some(off),
        BinaryOp::Sub => Some(-off),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/pin_glue/tests.rs"]
mod tests;
