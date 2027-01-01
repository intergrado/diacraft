//! The glue of an attached event as DiaCraft writes it: the pin of the event to a connection point of its activity.

use std::sync::Arc;

use diacraft_doc::event_glue::EventGlue;
use diacraft_doc::{Cell, CellAddr, Document, Shape, ShapeRef, SheetRef};

use super::outline::Outline;
use super::record;
use super::side::Side;
use super::stand::point_for;
use crate::draw::pin_glue::PinGlue;
use crate::draw::read::Reader;
use crate::draw::remap::freeze_refs_of;
use crate::draw::route::P;
use crate::draw::{Problem, shape_mut};

/// The cells of the pin.
const PIN: [&str; 2] = ["PinX", "PinY"];

/// The glue of the event at `at`, whose pin is at `pin` in the frame of its parent and which stands on the side `side` of the activity at `on`, to the point of the activity nearest it
/// ([`point_for`]). `None` for an activity with no connection point.
pub(super) fn glue_at(
    reader: &Reader<'_>,
    (at, pin): (&ShapeRef, P),
    (activity, on): (u32, &ShapeRef),
    (outline, side): (Outline, Side),
) -> Option<PinGlue> {
    let (point, off) = point_for(reader, (at, pin), on, (outline, side))?;
    Some(PinGlue { target: activity, index: point.index, off })
}

/// Glues the event at `at`, whose pin is at `pin` in the frame of its parent, as `glue` says. `was` is the glue it had.
pub(super) fn write(doc: &mut Document, page: u32, at: &ShapeRef, (glue, pin): (&PinGlue, P), was: Option<&EventGlue>) -> Result<(), Problem> {
    if let Some(was) = was.filter(|was| !was.is_by_pin()) {
        record::let_go_of(doc, page, at, was);
    }
    let event = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the event went away"))?;
    let mut sheet = event.counted_sheet();
    for (name, cell) in glue.cells(pin) {
        sheet.set_cell(&CellAddr::direct(name), cell)?;
    }
    Ok(())
}

/// Makes the pin of `event` the numbers it shows where it names the shape `activity`.
pub(super) fn let_go(event: &mut Shape, activity: u32) {
    let sheet = freeze_refs_of(&event.sheet, &PIN, |id| id == activity);
    if !Arc::ptr_eq(&sheet, &event.sheet) {
        event.sheet = sheet;
    }
}

/// Whether a `GUARD` protects a cell of the pin of the shape at `at`, which no glue is written over.
pub(super) fn is_guarded(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let formula = |name: &str| reader.resolver().resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell);
    PIN.iter().any(|name| formula(name).is_some_and(Cell::is_guarded))
}
