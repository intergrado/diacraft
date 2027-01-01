//! A line's end held by a guide point (`docs/commands/page.md`, "Guides").
//!
//! The two cells of the end are the point's own pins, so the end goes along with it on both axes by recalculation. **The end of a connector that is let go on a point is not held**
//! ([`EndGuides::holds_a_connector`](super::EndGuides::holds_a_connector)): it lands there with plain numbers. One that a file holds goes on being held. Which ends a point holds is read from
//! the rows alone, whatever the formulas are, and [`form`] is the one place where the cells and the rows of such a hold are written.

use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, CellEdit, Connect, Document, SheetRef};

use super::super::Axis;
use super::super::page::{SnapPage, is_point};
use super::guides_of;
use super::line_end::{cells_of, held_cell, line_at, parts_of, put_rows, row};
use super::point_form::{own_pin, to_own_pin};
use crate::draw::{Problem, Reader, Which, settle, units_per_inch, write_cells};

type P = (f64, f64);

/// The ends of the lines of a page that its guide points hold: the `ID` of the line and the name of the end's cell.
pub(super) type PointEnds = HashSet<(u32, &'static str)>;

/// What holds an end: its two cells and its rows.
type Form = (Vec<(&'static str, Cell)>, Vec<Connect>);

/// Holds the end `which` of line `id` by the guide point `guide`, puts it there and settles the page. → whether it is held: a line in a group and a point that is not there leave the end free.
pub(super) fn hold_by_point(doc: &mut Document, page: u32, id: u32, which: Which, guide: u32) -> Result<bool, Problem> {
    let Some(at) = line_at(doc, page, id) else { return Ok(false) };
    let Some(point) = SnapPage::read(doc, page).and_then(|snap| snap.points.iter().find(|p| p.id == guide).copied()) else { return Ok(false) };
    let k = units_per_inch(doc, page);
    let (cells, rows) = form((id, which), guide, (point.at.0 * k, point.at.1 * k));
    let sheet = SheetRef::Shape(at);
    let before = doc.clone();
    write_cells(doc, cells.into_iter().map(|(name, cell)| (sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell))).collect())?;
    put_rows(doc, page, id, which, rows)?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(true)
}

/// What holds the end `which` of line `id` by the guide point `guide`, which is at `place` in drawing units: the end's two cells, each the point's own pin, and a row from each to that pin.
fn form((id, which): (u32, Which), guide: u32, place: P) -> Form {
    let cells = cells_of(which).into_iter().zip([Axis::X, Axis::Y]).zip([place.0, place.1]).zip(parts_of(which));
    cells.map(|(((name, axis), value), part)| ((name, held_cell(&own_pin(axis, guide), value)), to_own_pin(axis, row(id, name, part, guide)))).unzip()
}

/// The ends that the guide points of a page hold, as the rows say. One pass over the page's guides and, when one is a point, one over its rows.
pub(super) fn held_by_points(doc: &Document, page: u32) -> PointEnds {
    let points: HashSet<u32> = {
        let reader = Reader::new(doc);
        guides_of(doc, page).into_iter().filter(|(_, at)| is_point(&reader, at)).map(|(id, _)| id).collect()
    };
    let Some(p) = doc.page(page).filter(|_| !points.is_empty()) else { return PointEnds::new() };
    crate::tally::snap::rows_read(p.connects.len());
    let names = [Which::Begin, Which::End].map(cells_of);
    let named = |cell: &str| names.iter().flatten().copied().find(|name| *name == cell);
    p.connects.iter().filter(|c| points.contains(&c.to_sheet)).filter_map(|c| Some((c.from_sheet, named(c.from_cell.as_deref()?)?))).collect()
}
