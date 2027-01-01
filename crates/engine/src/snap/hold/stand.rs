//! How a shape stands on the page when a guide holds it: the box it aligns by, its pin, and the formulas of its pins.
//!
//! A shape that is not turned aligns by its own box, flipped or not, one turned by quarter turns by its box on the page, and any other by the upright box round the paths it draws,
//! which is the box the snap pulls. The pin formulas of a shape that is not turned are of its own size and its flips. A pin of a turned one is its alignment cell plus a
//! fixed length, the distance from the held part to the pin.

use std::collections::HashMap;

use diacraft_doc::{Cell, Document, FormulaSlot, SheetRef};
use diacraft_formula::{BinaryOp, Expr};

use super::super::subject::bounds_each;
use super::super::{Anchor, Axis, Rect};
use super::{axis_of, cell_for, no_turn, pin_formula, place_of, point_form};
use crate::draw::{Reader, units_per_inch};
use crate::stencil::number_text;

/// How a shape stands, in drawing units: the box it aligns by and its pin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stand {
    low: P,
    high: P,
    pub(super) pin: P,
    pub(super) is_turned: bool,
    /// Whether it is flipped left to right, and top to bottom.
    flips: (bool, bool),
}

type P = (f64, f64);

/// The boxes on the page of the turned shapes, by their `ID`s, in drawing units.
pub(super) type Boxes = HashMap<u32, Rect>;

impl Stand {
    /// How the shape `id` at `sheet`, on a page of `k` drawing units to a paper inch, stands: its box from `boxes` when it is turned. `None` for one whose numbers are none, or whose box is not
    /// there.
    pub(super) fn of(reader: &Reader<'_>, sheet: &SheetRef, id: u32, k: f64, boxes: &Boxes) -> Option<Stand> {
        let pose = reader.pose(sheet);
        let is_turned = !no_turn(pose.angle);
        let (low, high) = if is_turned {
            let b = boxes.get(&id)?;
            ((b.x0, b.y0), (b.x1, b.y1))
        } else {
            let (w, h) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
            // How far the low side is from the pin: a flip puts the local pin as far from the other side.
            let before = |size: f64, loc: f64, flipped: bool| if flipped { size - loc } else { loc };
            let low = (pose.pin.0 - before(w, pose.loc.0, pose.flip_x), pose.pin.1 - before(h, pose.loc.1, pose.flip_y));
            (low, (low.0 + w, low.1 + h))
        };
        let all = [low.0, low.1, high.0, high.1, pose.pin.0, pose.pin.1, k];
        (all.iter().all(|v| v.is_finite()) && k > 0.0).then_some(Stand { low, high, pin: pose.pin, is_turned, flips: (pose.flip_x, pose.flip_y) })
    }

    /// The middle of the box.
    pub(super) fn middle(&self) -> P {
        ((self.low.0 + self.high.0) / 2.0, (self.low.1 + self.high.1) / 2.0)
    }

    /// Where the part `anchor` of the box is along `axis`; `None` for a connection point.
    pub(super) fn part(&self, axis: Axis, anchor: Anchor) -> Option<f64> {
        let (low, high) = if axis == Axis::X { (self.low.0, self.high.0) } else { (self.low.1, self.high.1) };
        match anchor {
            Anchor::Low => Some(low),
            Anchor::Middle => Some((low + high) / 2.0),
            Anchor::High => Some(high),
            Anchor::Point => None,
        }
    }

    /// The shape carried by `by`.
    pub(super) fn carried(&self, by: P) -> Stand {
        let go = |p: P| (p.0 + by.0, p.1 + by.1);
        Stand { low: go(self.low), high: go(self.high), pin: go(self.pin), ..*self }
    }

    /// The formula of the pin that follows the alignment cell `cell`, which holds `at`: it leaves the pin where it is.
    pub(super) fn pin_of(&self, cell: &str, at: f64) -> String {
        let (pin, flipped) = if axis_of(cell) == Some(Axis::X) { (self.pin.0, self.flips.0) } else { (self.pin.1, self.flips.1) };
        if !self.is_turned {
            return pin_formula(cell, flipped).to_owned();
        }
        let off = pin - at;
        let length = number_text(off.abs());
        let sign = if off < 0.0 && length != "0" { '-' } else { '+' };
        format!("{cell}{sign}{length} DL")
    }

    /// [`Stand::pin_of`] for a shape held at a guide point.
    pub(super) fn pin_at_point(&self, cell: &str, at: f64) -> String {
        let flipped = if axis_of(cell) == Some(Axis::X) { self.flips.0 } else { self.flips.1 };
        if self.is_turned || flipped { self.pin_of(cell, at) } else { point_form::pin_formula(cell).to_owned() }
    }
}

/// The boxes of those of the shapes `shapes` that are turned, as the snap has them, under one budget for all.
pub(super) fn boxes_of(doc: &Document, page: u32, shapes: impl Iterator<Item = (u32, SheetRef)>) -> Boxes {
    let k = units_per_inch(doc, page);
    let turned: Vec<u32> = {
        let reader = Reader::new(doc);
        shapes.filter(|(_, sheet)| !no_turn(reader.pose(sheet).angle)).map(|(id, _)| id).collect()
    };
    if turned.is_empty() {
        return Boxes::new();
    }
    let rects = bounds_each(doc, page, &turned).map(|each| each.rects).unwrap_or_default();
    let units = |r: Rect| Rect { x0: r.x0 * k, y0: r.y0 * k, x1: r.x1 * k, y1: r.y1 * k };
    turned.into_iter().zip(rects.into_iter().map(units)).collect()
}

/// The alignment cell that a pin's formula follows by a fixed length: `AlignLeft+0.5 DL`. `None` for any other formula.
pub(super) fn followed_by_length(pin: &Cell) -> Option<&'static str> {
    let FormulaSlot::Local(formula) = &pin.formula else { return None };
    let Ok(Expr::Binary(BinaryOp::Add | BinaryOp::Sub, cell, length)) = &formula.ast else { return None };
    let (Expr::Ref(cell), Expr::Number(_)) = (&**cell, &**length) else { return None };
    match cell.path.as_slice() {
        [only] if cell.qualifiers.is_empty() && only.index.is_none() => place_of(&only.name).and_then(|(axis, anchor)| cell_for(axis, anchor)),
        _ => None,
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/snap/hold/stand/kani_proofs.rs"]
mod kani_proofs;
