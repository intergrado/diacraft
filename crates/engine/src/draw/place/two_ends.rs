//! A shape with two ends and a height of its own: a block arrow drawn as a line, a wall, a pipe (`docs/commands/shapes.md`).
//! What may be written to its `Height` is asked here by `shape.size`, so Size & Position's Height box, and by the window for the two handles in
//! the middle of its long sides. A drawn arc's height is its bow, which has one handle of its own.

use diacraft_doc::{Cell, CellAddr, Document, ShapeRef, SheetRef};

use crate::draw::arrange::SAME_PLACE;
use crate::draw::connector_split::is_connector;
use crate::draw::pen::oned::is_drawn_line;
use crate::draw::pen::vertices::{self, ListedRow, Listing};
use crate::draw::protect::{Lock, is_on};
use crate::draw::read::Reader;
use crate::draw::require_shape;

/// A drawn arc's handle on its bow: the section and the row of its arc, and the arc's control point in paper inches on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bow {
    pub section: u32,
    pub row: u32,
    pub at: (f64, f64),
}

/// Why the height of a shape with two ends cannot be changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoHeight {
    /// A connector: its height, where it holds one, is the run of its route and no thickness.
    Connector,
    /// A straight line, which has none.
    Flat,
    /// Its `Height` is held by `GUARD`, its own or its master's.
    Guarded,
    /// `LockHeight` is set.
    Locked,
}

/// The height of the shape with two ends at `sheet`, which a person may change, or why they may not. A wide arrow or a pair of lines is a
/// connector here: its width is a cell of its own.
pub(crate) fn own_height(reader: &Reader<'_>, sheet: &SheetRef) -> Result<f64, NoHeight> {
    if is_connector(reader, sheet) {
        return Err(NoHeight::Connector);
    }
    let height = reader.number(sheet, "Height");
    if !height.is_finite() || height.abs() <= SAME_PLACE {
        return Err(NoHeight::Flat);
    }
    held(reader, sheet).map_or(Ok(height), Err)
}

/// What holds the `Height` of the shape at `sheet`, if anything does: a `GUARD`, its own or its master's, or `LockHeight`.
fn held(reader: &Reader<'_>, sheet: &SheetRef) -> Option<NoHeight> {
    let found = reader.resolver().resolve(sheet, &CellAddr::direct("Height"));
    if found.and_then(|found| found.formula.cell).is_some_and(Cell::is_guarded) {
        return Some(NoHeight::Guarded);
    }
    is_on(reader, sheet, Lock::Height).then_some(NoHeight::Locked)
}

/// Whether the shape with two ends at `sheet` has a height of its own, which a person may or may not be allowed to change: not a connector
/// and not a straight line.
pub(crate) fn has_height(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    !matches!(own_height(reader, sheet), Err(NoHeight::Connector | NoHeight::Flat))
}

/// The words of a height that shape `id` cannot take for what it is: a connector, a straight line.
pub(crate) fn refused(id: u32) -> String {
    format!(crate::said!("shape {id} is a line or a connector: it is sized by its ends, and has no height of its own"), id = id)
}

/// The height, in drawing units, of shape `id` of `page` where the window gives it a handle in the middle of each long side: a
/// shape with two ends whose height a person may change, and more than nothing. A drawn path of one segment has none: its height is
/// its bow.
pub fn side_handle_height(doc: &Document, page: u32, id: u32) -> Option<f64> {
    let sheet = SheetRef::Shape(require_shape(doc, page, id).ok()?);
    let reader = Reader::new(doc);
    if !reader.is_one_d(&sheet) || drawn_segment(doc, page, id).is_some() {
        return None;
    }
    own_height(&reader, &sheet).ok().filter(|height| *height > 0.0)
}

/// The handle on the bow of shape `id` of `page`: a drawn arc whose height a person may change, one segment of a line with two
/// ends, flat or bowed. `None` for any other shape: a straight line, a path of several segments, a connector drawn as an arc.
pub fn bow_handle(doc: &Document, page: u32, id: u32) -> Option<Bow> {
    let (listing, section, arc) = drawn_segment(doc, page, id)?;
    if !listing.editable || !arc.editable || !arc.kind.ends_with("ArcTo") {
        return None;
    }
    let sheet = SheetRef::Shape(require_shape(doc, page, id).ok()?);
    if held(&Reader::new(doc), &sheet).is_some() {
        return None;
    }
    Some(Bow { section, row: arc.row, at: arc.control? })
}

/// The points of the drawn line `id` whose path is a move and one segment, with that segment's section and row.
fn drawn_segment(doc: &Document, page: u32, id: u32) -> Option<(Listing, u32, ListedRow)> {
    if !one_segment_path(doc, &require_shape(doc, page, id).ok()?) || !is_drawn_line(doc, page, id) {
        return None;
    }
    let listing = vertices::list(doc, page, id).ok()?;
    let [section] = listing.sections.as_slice() else { return None };
    let [first, segment] = section.rows.as_slice() else { return None };
    if section.no_show || !first.kind.ends_with("MoveTo") {
        return None;
    }
    let (number, segment) = (section.section, segment.clone());
    Some((listing, number, segment))
}

/// Whether the path of the shape at `at` is one section of two rows. Asked before its points are listed, which costs by the row: a
/// freehand line holds thousands, and the window asks in every frame. A drawn line has no master, so its rows are all its own.
fn one_segment_path(doc: &Document, at: &ShapeRef) -> bool {
    let Some(shape) = doc.shape(at) else { return false };
    let mut paths = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry");
    let (Some(path), None) = (paths.next(), paths.next()) else { return false };
    path.rows.len() == 2
}
