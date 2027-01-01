//! The connection point an end glued to a place of a path takes: the one the shape has there already, or a row appended to its own `Connection` section.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Rows, Section, SectionKey, ShapeRef, SheetRef, Source, Value, section_class};

use super::{MAX_ROWS, SAME_POINT};
use crate::draw::conn_points::numbers::{Numbering, close_up, lay_out};
use crate::draw::conn_refs::ScanWork;
use crate::draw::read::Reader;
use crate::draw::route::{P, distance};
use crate::draw::rows::{length, plain};
use crate::draw::{Problem, require_shape, shape_mut};
use crate::snap::SnapSettings;

fn zero_cell() -> Cell {
    Cell::constant(Value::from_text("0"))
}

/// The number the next row of the `Connection` section of the shape at `at` takes: past every row the section holds, its own and those a master or a style gives, a
/// row that marks an inherited point as deleted among them (a row written over such a number is not read). And, when the sheet deleted the section it is given, the rows
/// that keep the given ones deleted while the section holds a row of the sheet's own again.
fn next_row(reader: &Reader<'_>, at: &ShapeRef) -> (u32, Vec<Arc<Row>>) {
    let sheet = SheetRef::Shape(at.clone());
    let key = SectionKey::new("Connection", None);
    let layers = reader.resolver().lookup_layers(&sheet, section_class("Connection")).unwrap_or_default();
    let sections = layers.iter().filter_map(|(source, layer)| Some((matches!(source, Source::Local), layer.section(&key)?)));
    let (mut deleted, mut last, mut given) = (false, None, Vec::new());
    for (local, section) in sections {
        deleted |= local && section.del;
        for row in section.rows.iter() {
            last = last.max(row.ix);
            if !local {
                given.push(Arc::new(Row { del: true, ix: row.ix, name: row.name.clone(), ..Row::default() }));
            }
        }
    }
    let points = reader.connection_points(at).iter().map(|p| p.index).max();
    let next = last.max(points).map_or(0, |last| last.saturating_add(1));
    (next, if deleted { given } else { Vec::new() })
}

/// The row of number `ix` for an end glued to a place of a path, at `local` in the frame of the shape: plain values, and `DirX`, `DirY` and `Type` 0. `AutoGen` is 1 for a point that goes with
/// its last end (`goes`), and 0 for one that stays.
fn line_row(ix: u32, local: P, goes: bool) -> Result<Row, Problem> {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    for (name, cell) in [
        ("X", length(local.0)),
        ("Y", length(local.1)),
        ("DirX", zero_cell()),
        ("DirY", zero_cell()),
        ("Type", zero_cell()),
        ("AutoGen", if goes { plain(1.0) } else { zero_cell() }),
    ] {
        row.put_cell(&CellName::new(name), cell).map_err(|e| Problem::failed(format!("the connection point cannot be put on the connector: {e}")))?;
    }
    Ok(row)
}

/// Adds `row` after the others of the shape's own `Connection` section. `gone` are the rows that stand deleted in a section the sheet takes back ([`next_row`]).
fn append_row(doc: &mut Document, page: u32, path: &[u32], row: Row, gone: Vec<Arc<Row>>) -> Result<(), Problem> {
    let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("the connector went away"))?;
    let mut counted = shape.counted_sheet();
    let held = counted.sheet.sections.iter().position(|s| s.name.as_str() == "Connection" && s.ix.is_none());
    let mut section = match held.and_then(|i| counted.sheet.sections.get(i)) {
        Some(section) if !section.del => Section::clone(section),
        _ => Section::new("Connection", None),
    };
    let mut rows: Vec<Arc<Row>> = section.rows.iter().cloned().chain(gone).collect();
    rows.push(Arc::new(row));
    section.replace_rows(Rows::from(rows));
    let section = Arc::new(section);
    match held.and_then(|i| counted.sheet.sections.get_mut(i)) {
        Some(slot) => *slot = section,
        None => {
            counted.push_section(section);
        }
    }
    Ok(())
}

/// The connection point of the line `shape` that an end at `at` (on the page) is glued to: the one it has there already (within 1E-6 inch), else a row appended at `local`, with the next
/// number. For an end whose row was not there when its spot was worked out (a second end of one connector, let go at the place of the first).
///
/// **Whether the point goes with its last end** is up to the drawing: it does while Shape geometry is ticked under Glue to, which glues an end to any place of a path as to the edge of a shape,
/// and with that box clear it stays.
pub(in crate::draw) fn point_at(doc: &mut Document, page: u32, shape: u32, at: P, local: P) -> Result<u32, Problem> {
    let goes = SnapSettings::of(doc).glue_geometry;
    point_or(doc, page, shape, at, |ix| line_row(ix, local, goes))
}

/// [`point_at`] with the row that `row` makes of the next number, for a shape that has no connection point at `at`. Points that are numbered take the first number
/// free, so that they stay numbered with no gap; a section whose rows have names takes the number past every row.
pub(in crate::draw) fn point_or(
    doc: &mut Document,
    page: u32,
    shape: u32,
    at: P,
    row: impl FnOnce(u32) -> Result<Row, Problem>,
) -> Result<u32, Problem> {
    let path = require_shape(doc, page, shape)?;
    let k = crate::draw::units_per_inch(doc, page);
    {
        let reader = Reader::new(doc);
        let points = reader.connection_points(&path);
        if let Some(held) = points.iter().find(|p| distance((p.x, p.y), at) <= SAME_POINT * k) {
            return Ok(held.index);
        }
        if points.len() >= MAX_ROWS {
            return Err(Problem::bad(format!("shape {shape} holds {MAX_ROWS} connection points already: no more is added to it")));
        }
    }
    // An earlier drawing may hold a gap: it is closed before a point comes.
    close_up(doc, page, &path, &mut ScanWork::new())?;
    let numbering = Numbering::of(&Reader::new(doc), &path);
    if let Some(numbering) = numbering {
        let (numbering, next) = numbering.with_last();
        lay_out(doc, &path, &numbering, &[], Some(row(next)?))?;
        return Ok(next);
    }
    let (next, gone) = next_row(&Reader::new(doc), &path);
    append_row(doc, page, &path.path, row(next)?, gone)?;
    Ok(next)
}
