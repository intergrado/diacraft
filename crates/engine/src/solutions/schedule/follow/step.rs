//! What a shape that goes along is given, and what may be given to it.

use diacraft_doc::{CellAddr, Document, FormulaSlot, ShapeRef, SheetRef};

use super::stand::{Goal, SAME_WAY, Stand, apart, turn};
use crate::draw::layers::{Layer, Locks};
use crate::draw::move_lock::{Held, MoveLock, held_one};
use crate::draw::route::P;
use crate::draw::{MAX_COORD, Reader, tidy_angle};

/// The cells that hold the ends of a one-dimensional shape.
const ENDS: [(&str, &str); 2] = [("BeginX", "BeginY"), ("EndX", "EndY")];

/// What one shape that goes along is given.
#[derive(Clone, Debug)]
pub(super) struct Step {
    pub(super) id: u32,
    pub(super) at: ShapeRef,
    /// How far it goes, in the frame of its parent.
    by: P,
    width: Option<f64>,
    /// The turn it gets, in the frame of its parent; `None` when it keeps the one it has.
    pub(super) angle: Option<f64>,
}

impl Step {
    /// What takes the shape `id` at `at` to `goal`; `None` when it is there, and when the goal is no place that a page has.
    pub(super) fn to(reader: &Reader<'_>, (id, at): (u32, &ShapeRef), goal: &Goal, near: f64) -> Option<Step> {
        if ![goal.pin.0, goal.pin.1, goal.width.unwrap_or(0.0)].iter().all(|n| n.is_finite() && n.abs() <= MAX_COORD) {
            return None;
        }
        let (sheet, stands) = (SheetRef::Shape(at.clone()), Stand::read(reader, at));
        let away = |to: f64, from: f64| if (to - from).abs() > near { to - from } else { 0.0 };
        let on_page = (away(goal.pin.0, stands.pin.0), away(goal.pin.1, stands.pin.1));
        // A distance of the page is carried into the frame of the shape's group; for a shape of the page it is that distance.
        let by = if at.path.len() > 1 { reader.vector_from_page(at, on_page) } else { on_page };
        let is_line = reader.is_one_d(&sheet);
        let width = goal
            .width
            .filter(|to| !is_line && apart((*to, 0.0), (stands.size.0, 0.0), near) && takes_a_number(reader, &sheet, &CellAddr::direct("Width")));
        let left = turn(reader.vector_from_page(at, stands.way), reader.vector_from_page(at, goal.way));
        let turns = !is_line && left.abs() > SAME_WAY && takes_a_number(reader, &sheet, &CellAddr::direct("Angle"));
        let angle = turns.then(|| tidy_angle(reader.number(&sheet, "Angle") + left));
        (by != (0.0, 0.0) || width.is_some() || angle.is_some()).then(|| Step { id, at: at.clone(), by, width, angle })
    }

    /// The step as the move locks of the shape leave it, and the shape for the answer when they held it: it goes along on a free axis alone, and keeps its size and its turn.
    pub(super) fn held(self, reader: &Reader<'_>, doc: &Document) -> (Option<Step>, Option<Held>) {
        let (kept, axes) = MoveLock::of(reader, &SheetRef::Shape(self.at.clone())).hold(self.by);
        if !axes.any() {
            return (Some(self), None);
        }
        let stayed = kept == (0.0, 0.0);
        let held = held_one(doc, &self.at, self.id, axes, stayed);
        ((!stayed).then_some(Step { by: kept, width: None, angle: None, ..self }), Some(held))
    }

    /// The lengths that the step writes, each with its cell. `reader` reads the drawing that the step was made for.
    pub(super) fn lengths(&self, reader: &Reader<'_>) -> Vec<(&'static str, f64)> {
        let sheet = SheetRef::Shape(self.at.clone());
        let mut out: Vec<(&'static str, f64)> = Vec::new();
        for (x, y) in places(reader, &sheet) {
            for (name, by) in [(*x, self.by.0), (*y, self.by.1)] {
                if by != 0.0 && takes_a_number(reader, &sheet, &CellAddr::direct(name)) {
                    out.push((name, reader.number(&sheet, name) + by));
                }
            }
        }
        out.extend(self.width.map(|to| ("Width", to)));
        out
    }
}

/// Whether the edit may put numbers in the cells that hold the place of the shape at `at`: a formula there that reads a cell is worked out by the evaluator, and one in `GUARD` stays. Of a
/// one-dimensional shape one free end is enough, since the other is held by what it is glued to.
pub(super) fn is_free(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let takes = |name: &str| takes_a_number(reader, &sheet, &CellAddr::direct(name));
    places(reader, &sheet).iter().any(|(x, y)| takes(x) && takes(y))
}

/// The first locked layer of `page` that the shape at `at` is on. A page whose lists of layers are too much to read holds none back.
pub(super) fn locked_layer(reader: &Reader<'_>, locks: &mut Locks, page: u32, at: &ShapeRef) -> Option<Layer> {
    let shape = reader.doc().shape(at)?;
    locks.of(reader.worked(), page, shape, || SheetRef::Shape(at.clone())).unwrap_or_default()
}

/// The pairs of cells that hold the place of a shape: its pin, or the ends of a one-dimensional one.
fn places(reader: &Reader<'_>, sheet: &SheetRef) -> &'static [(&'static str, &'static str)] {
    if reader.is_one_d(sheet) { &ENDS } else { &[("PinX", "PinY")] }
}

/// Whether the cell at `addr` holds a number, or a formula that reads no cell and is not in `GUARD`.
pub(super) fn takes_a_number(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    let Some(cell) = reader.resolver().resolve(sheet, addr).and_then(|found| found.formula.cell) else { return true };
    match &cell.formula {
        FormulaSlot::Local(formula) => !cell.is_guarded() && diacraft_formula::reference_spans(&formula.source).is_ok_and(|read| read.is_empty()),
        _ => true,
    }
}
