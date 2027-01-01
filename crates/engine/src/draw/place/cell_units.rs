//! The unit that a length of a shape shows in (`docs/commands/shapes.md`): the `U` of the cell that holds it, beside a number that is inches whatever the unit says.
//!
//! * [`frame_units`] reads the units of where a shape is and how big, for the fields of Size & Position. `lengths::cell_unit` has the rule.
//! * [`give_unit`] writes the unit a length was typed in.
//! * [`in_its_unit`] keeps it when a drag or a glue writes the cell again.
//!
//! `new_units.rs` gives what DiaCraft makes by itself the unit of its page.

use std::sync::Arc;

use diacraft_doc::{CachedUnit, Cell, CellAddr, CellEdit, CellWrite, Document, Resolver, Sheet, SheetRef, WriteOrigin};
use diacraft_units::{Measure, Unit, parse_unit};

use super::arrange::SAME_PLACE;
use super::new_units::{PLACE, SIZE};
use super::placement::{ShapePlacement, placements};
use crate::draw::Problem;
use crate::draw::page_setup::measurement_units;
use crate::draw::read::Reader;
use crate::lengths::{cell_unit, written_unit};

/// The units of the lengths that say where a shape is and how big. The length of a line has the unit of its `Width`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameUnits {
    pub pin: (Unit, Unit),
    pub width: Unit,
    pub height: Unit,
    pub begin: (Unit, Unit),
    pub end: (Unit, Unit),
}

/// A length of a shape that a command sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Length {
    X,
    Y,
    Width,
    Height,
    BeginX,
    BeginY,
    EndX,
    EndY,
    /// The distance between the ends of a line.
    Between,
}

impl Length {
    /// The cell whose unit the length shows in.
    fn cell(self) -> &'static str {
        match self {
            Length::X => "PinX",
            Length::Y => "PinY",
            Length::Width | Length::Between => "Width",
            Length::Height => "Height",
            Length::BeginX => "BeginX",
            Length::BeginY => "BeginY",
            Length::EndX => "EndX",
            Length::EndY => "EndY",
        }
    }

    /// The length as `shape.placement` gives it. The height of a wide arrow is how wide it is.
    fn of(self, place: &ShapePlacement) -> Option<f64> {
        let line = place.line.as_ref();
        match self {
            Length::X => Some(place.pin.0),
            Length::Y => Some(place.pin.1),
            Length::Width => Some(place.width),
            Length::Height => Some(line.and_then(|line| line.across).unwrap_or(place.height)),
            Length::BeginX => line.map(|line| line.begin.at.0),
            Length::BeginY => line.map(|line| line.begin.at.1),
            Length::EndX => line.map(|line| line.end.at.0),
            Length::EndY => line.map(|line| line.end.at.1),
            Length::Between => line.map(|line| line.length),
        }
    }
}

/// The `U` that the cell `name` directly under `sheet` shows in, its own or that of the cell it inherits from.
pub(crate) fn said_unit(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Option<Arc<str>> {
    said_unit_at(res, sheet, &CellAddr::direct(name))
}

/// [`said_unit`] of any cell of the sheet, one in a row of its text too.
pub(crate) fn said_unit_at(res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<Arc<str>> {
    let found = res.resolve(sheet, addr)?;
    let of = |cell: Option<&Cell>| cell.and_then(|cell| cell.unit.clone());
    of(found.value.cell).or_else(|| of(found.formula.cell))
}

/// The unit that `page` measures in.
pub(crate) fn units_of_page(doc: &Document, page: u32) -> Unit {
    measurement_units(&Reader::new(doc), page)
}

/// The units that the lengths of the shape at `sheet` show in, on a page that measures in `page`.
pub(super) fn frame_units(reader: &Reader<'_>, sheet: &SheetRef, page: Unit) -> FrameUnits {
    let unit = |name: &str| cell_unit(said_unit(reader.resolver(), sheet, name).as_deref(), page);
    FrameUnits {
        pin: (unit("PinX"), unit("PinY")),
        width: unit("Width"),
        height: unit("Height"),
        begin: (unit("BeginX"), unit("BeginY")),
        end: (unit("EndX"), unit("EndY")),
    }
}

/// Gives the cells of the lengths `asked` of the shapes `ids` the unit `unit`, each with what was asked of it in the page's drawing units. **Only where the shape has that length now**: a lock
/// or a guard that put the value back keeps the unit too. The number and the formula of a cell stay, and a cell that a shape has of its master becomes the shape's own with the number it
/// shows. → whether any cell showed in another unit.
pub(crate) fn give_unit(doc: &mut Document, page: u32, ids: &[u32], asked: &[(Length, f64)], unit: Unit) -> Result<bool, Problem> {
    let mut writes = Vec::new();
    {
        let reader = Reader::new(doc);
        let page_unit = measurement_units(&reader, page);
        let code = written_unit(unit, page_unit).code();
        for place in placements(doc, page, ids)? {
            let Some(at) = reader.find(page, place.id) else { continue };
            let sheet = SheetRef::Shape(at);
            for (length, wanted) in asked {
                if !length.of(&place).is_some_and(|now| (now - wanted).abs() <= SAME_PLACE) {
                    continue;
                }
                let addr = CellAddr::direct(length.cell());
                if cell_unit(said_unit(reader.resolver(), &sheet, length.cell()).as_deref(), page_unit) == cell_unit(Some(code), page_unit) {
                    continue;
                }
                let held = reader.resolver().resolve(&sheet, &addr).and_then(|found| found.value.cell);
                if let Some(write) = held.and_then(|cell| in_unit(addr, cell, code)) {
                    writes.push((sheet.clone(), write));
                }
            }
        }
    }
    let changed = !writes.is_empty();
    doc.write_batch(writes)?;
    Ok(changed)
}

/// `cell`, which goes over the cell `name` of a shape whose own cells are `sheet`, in the unit of length that stood there. The builders of cells write `IN` or no unit whatever the shape said,
/// and an end of a line that is dragged, glued or let go of stays in its unit. An `IN` that stood there says no more than the new cell, which stays as it was built.
pub(crate) fn kept_unit(sheet: &Sheet, name: &str, mut cell: Cell) -> Cell {
    let says_nothing = matches!(cell.unit.as_deref(), None | Some("IN")) && PLACE.iter().chain(&SIZE).any(|length| *length == name);
    let is_chosen = |unit: &Arc<str>| parse_unit(unit).is_some_and(|unit| unit.measure() == Measure::Length && unit != Unit::Inch);
    let stood = || sheet.cell(name)?.unit.clone().filter(is_chosen);
    if let Some(unit) = says_nothing.then(stood).flatten() {
        cell.unit = Some(unit);
    }
    cell
}

/// [`kept_unit`] for an edit of the cell at `addr` of `sheet`, where that is a cell directly under a shape.
pub(crate) fn in_its_unit(doc: &Document, sheet: &SheetRef, addr: &CellAddr, edit: CellEdit) -> CellEdit {
    match (edit, sheet) {
        (CellEdit::Cell(cell), SheetRef::Shape(at)) if addr.section.is_none() && addr.row.is_none() => CellEdit::Cell(match doc.shape(at) {
            Some(shape) => kept_unit(&shape.sheet, addr.cell.as_str(), cell),
            None => cell,
        }),
        (edit, _) => edit,
    }
}

/// The write that leaves `cell`, which is at `addr`, as it is but for its unit, which is `code`. `None` for a cell with no value.
pub(super) fn in_unit(addr: CellAddr, cell: &Cell, code: &str) -> Option<CellWrite> {
    let edit = CellEdit::Cached { value: cell.value.clone()?, error: cell.error.clone(), unit: CachedUnit::Set(Arc::from(code)) };
    Some(CellWrite { addr, edit, origin: WriteOrigin::Evaluation })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/cell_units/tests.rs"]
mod tests;
