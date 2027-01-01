//! The pin of a shape: putting it at one of the nine places of its box, or at a point of its own frame (`docs/commands/shapes.md` "The pin").
//!
//! **What stays on the page is the pin or the shape** ([`Stays`]): where the pin stays, the shape goes by the change of its local pin, through its
//! turn and flips. A place is written as a formula of the size, the form makes the cell with, and a point as a value. A line has no pin
//! of its own and is refused. A shape that goes is routed, followed and held by its move locks as a move is; one that stays is only
//! recalculated (`settle_kept`).

use std::collections::HashSet;

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellEdit, Document, ShapeRef, SheetRef};

use super::placement::Place;
use super::scan;
use crate::draw::arrange::SAME_PLACE;
use crate::draw::guard_hold::Guarded;
use crate::draw::move_lock::{Held, MoveLock, held_one};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::settle::{settle, settle_kept};
use crate::draw::{Problem, checked, write_cells, write_length};
use crate::stencil::{length_cell, number_text};

/// Where the pin goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PinAt {
    /// One of the nine places, held as a formula of the size.
    Place(Place),
    /// A point of the shape's own frame, in the page's drawing units from the corner at (0, 0), held as a value.
    Local(P),
}

/// Which of the two keeps its place on the page when the pin is put at another place of the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stays {
    /// The shape: `PinX` and `PinY` follow the local pin.
    Shape,
    /// The pin (`PinX`, `PinY`): the shape goes by the change of its local pin.
    Pin,
}

/// What [`pin_shapes`] did.
#[derive(Debug, Default)]
pub(crate) struct Pinned {
    /// How many shapes changed.
    pub pinned: usize,
    /// The shapes that went somewhere on the page.
    pub moved: Vec<u32>,
    /// The shapes whose move locks left them as they were.
    pub locked: Vec<Held>,
    /// The cells a `GUARD` kept: a shape with a cell of the pin's move kept is left as it was, and listed here.
    pub guarded: Guarded,
}

/// The writes of [`pin_shapes`], and what follows them.
#[derive(Default)]
struct PinPlan {
    /// The local pins.
    cells: Vec<(SheetRef, CellAddr, CellEdit)>,
    /// `PinX` and `PinY`: of a shape that stays, or of one whose pin formula would follow the local pin.
    pins: Vec<(SheetRef, &'static str, f64)>,
    /// How far each shape that goes moves on the page.
    shifts: Vec<(u32, ShapeRef, P)>,
    done: Pinned,
}

/// The place a pin goes to in the shape's own frame, with the formulas of the size that hold a place.
struct Want {
    local: P,
    formulas: Option<(String, String)>,
}

/// Puts the pin of each shape named at `at`, with `stays` what keeps its place on the page. → what changed: a shape whose pin is at
/// the place already is not counted and not written, and when none changes the document is not touched. A shape that goes is moved as `shape.move`
/// moves one: its connectors are routed again, and what follows a move follows; one whose move locks hold a
/// part of the way is left as it is and listed.
///
/// The shapes are found with one walk of the page, whatever their number.
pub(crate) fn pin_shapes(doc: &mut Document, page: u32, ids: &[u32], at: PinAt, stays: Stays) -> Result<Pinned, Problem> {
    if let PinAt::Local((x, y)) = at {
        checked("x", x)?;
        checked("y", y)?;
    }
    let (_, found) = scan::named(doc, page, ids)?;
    let PinPlan { cells, pins, shifts, mut done } = plan_pins(doc, &found, at, stays)?;
    if done.pinned == 0 {
        return Ok(done);
    }
    let mut changes = Changes::default();
    for (sheet, addr, _) in &cells {
        changes.cells.push((sheet.clone(), addr.clone()));
    }
    for (sheet, name, _) in &pins {
        changes.cells.push((sheet.clone(), CellAddr::direct(name)));
    }
    let before = doc.clone();
    write_cells(doc, cells)?;
    for (sheet, name, value) in pins {
        write_length(doc, &sheet, name, checked(name, value)?)?;
    }
    if done.moved.is_empty() {
        settle_kept(doc, page, &changes)?;
    } else {
        settle(doc, &before, page, &done.moved, &[])?;
        done.guarded.merge(follow_pins(doc, page, &found, &shifts, &done.moved)?);
    }
    Ok(done)
}

/// The writes that put the pin of the shapes `found` at `at`, with none made yet.
fn plan_pins(doc: &Document, found: &[(u32, ShapeRef)], at: PinAt, stays: Stays) -> Result<PinPlan, Problem> {
    let mut plan = PinPlan::default();
    let reader = Reader::new(doc);
    for (id, shape) in found {
        let sheet = SheetRef::Shape(shape.clone());
        if reader.is_one_d(&sheet) {
            return Err(Problem::failed(format!("shape {id} is a line or a connector: its pin is where its ends put it")));
        }
        let want = wanted(&reader, &sheet, at);
        plan_pin(doc, &reader, (*id, shape), &want, stays, &mut plan);
    }
    Ok(plan)
}

/// Where `at` puts the pin of the shape `sheet`, in its own frame.
fn wanted(reader: &Reader<'_>, sheet: &SheetRef, at: PinAt) -> Want {
    match at {
        PinAt::Place(place) => {
            let (fx, fy) = place.fractions();
            let (width, height) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
            let formulas = (format!("Width*{}", number_text(fx)), format!("Height*{}", number_text(fy)));
            Want { local: (width * fx, height * fy), formulas: Some(formulas) }
        }
        PinAt::Local(point) => Want { local: point, formulas: None },
    }
}

/// Adds to `plan` the writes of one shape: nothing for a pin that is where `want` puts it, and for a shape that its move locks hold.
fn plan_pin(doc: &Document, reader: &Reader<'_>, (id, shape): (u32, &ShapeRef), want: &Want, stays: Stays, plan: &mut PinPlan) {
    let sheet = SheetRef::Shape(shape.clone());
    let pose = reader.pose(&sheet);
    let moves = ((want.local.0 - pose.loc.0).abs() > SAME_PLACE, (want.local.1 - pose.loc.1).abs() > SAME_PLACE);
    if !moves.0 && !moves.1 {
        return;
    }
    // The change of the local pin, and the same change as it is in the shape's parent (turned and flipped): the pin moves by that where the shape
    // stays, and the shape by its opposite where the pin stays.
    let by = (if moves.0 { want.local.0 - pose.loc.0 } else { 0.0 }, if moves.1 { want.local.1 - pose.loc.1 } else { 0.0 });
    let carried = pose.up_vector(by);
    let goes = match stays {
        Stays::Shape => (0.0, 0.0),
        Stays::Pin => (none_if_still(-carried.0), none_if_still(-carried.1)),
    };
    let (_, axes) = MoveLock::of(reader, &sheet).hold(goes);
    if axes.any() {
        plan.done.locked.push(held_one(doc, shape, id, axes, true));
        return;
    }
    let mut pins = Vec::new();
    match stays {
        Stays::Shape => follow_pin_cells(&mut pins, &sheet, &pose, carried),
        Stays::Pin => keep_pin_values(reader, &sheet, &pose, moves, &mut pins),
    }
    // A cell that the move of the pin would write and a `GUARD` keeps leaves the shape as it was: the rest of the writes would move it.
    let local = [("LocPinX", moves.0), ("LocPinY", moves.1)].into_iter().filter(|(_, written)| *written).map(|(name, _)| name);
    let mut kept = false;
    for name in local.chain(pins.iter().map(|(_, name, _)| *name)) {
        kept |= plan.done.guarded.keeps(reader, &sheet, id, name);
    }
    if kept {
        return;
    }
    plan.done.pinned = plan.done.pinned.saturating_add(1);
    let formulas = want.formulas.as_ref();
    if moves.0 {
        let cell = length_cell(formulas.map(|f| f.0.as_str()), want.local.0);
        plan.cells.push((sheet.clone(), CellAddr::direct("LocPinX"), CellEdit::Cell(cell)));
    }
    if moves.1 {
        let cell = length_cell(formulas.map(|f| f.1.as_str()), want.local.1);
        plan.cells.push((sheet.clone(), CellAddr::direct("LocPinY"), CellEdit::Cell(cell)));
    }
    plan.pins.append(&mut pins);
    if goes != (0.0, 0.0) {
        plan.done.moved.push(id);
        plan.shifts.push((id, shape.clone(), reader.parent_vector_to_page(shape, goes)));
    }
}

/// A distance of a move that is no move: the arithmetic of a turn leaves a little of one.
fn none_if_still(by: f64) -> f64 {
    if by.abs() > SAME_PLACE { by } else { 0.0 }
}

/// The pins of a shape that stays: each follows the local pin by the distance `carried`.
fn follow_pin_cells(pins: &mut Vec<(SheetRef, &'static str, f64)>, sheet: &SheetRef, pose: &Pose, carried: P) {
    for (name, was, by) in [("PinX", pose.pin.0, carried.0), ("PinY", pose.pin.1, carried.1)] {
        if by.abs() > SAME_PLACE {
            pins.push((sheet.clone(), name, was + by));
        }
    }
}

/// The pins of a shape whose pin stays: a pin formula that reads the local pin that changes (a hold to a guide writes one) would take the
/// pin along, so the pin is written with the value it has, and the hold is judged as after any write of a pin.
fn keep_pin_values(reader: &Reader<'_>, sheet: &SheetRef, pose: &Pose, moves: (bool, bool), pins: &mut Vec<(SheetRef, &'static str, f64)>) {
    for (name, local, moves, value) in [("PinX", "LocPinX", moves.0, pose.pin.0), ("PinY", "LocPinY", moves.1, pose.pin.1)] {
        let formula = reader.resolver().resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell);
        if moves && crate::snap::hold::reads(formula, local) {
            pins.push((sheet.clone(), name, value));
        }
    }
}

/// What goes with the shapes that moved: the callouts tied to them, and the members and items of the ones that are containers and lists. → the cells a `GUARD` kept of their moves.
fn follow_pins(doc: &mut Document, page: u32, found: &[(u32, ShapeRef)], shifts: &[(u32, ShapeRef, P)], moved: &[u32]) -> Result<Guarded, Problem> {
    let moved: HashSet<u32> = moved.iter().copied().collect();
    let left: HashSet<u32> = found.iter().map(|(id, _)| *id).filter(|id| !moved.contains(id)).collect();
    let follow = crate::draw::callouts::followers_held(doc, page, shifts, &left)?;
    if !follow.shapes.is_empty() {
        crate::draw::shapes::move_planned(doc, page, &follow.shapes, 0, &follow.locks)?;
    }
    Ok(follow.guarded)
}
