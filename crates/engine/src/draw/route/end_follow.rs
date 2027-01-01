//! **The path of a one-dimensional shape whose ends the opening of a file moved** (`docs/commands/file.md`): an end that the file's list of connections glues goes
//! to what it is glued to, and a path that ran from the begin to the end of the shape runs from the one to the other still. The corners stay where they are on the
//! page, and the legs at the ends follow square, as a fixed route does. The path is then straight lines through its corners.

use std::sync::Arc;

use diacraft_doc::{Document, Row, SectionKey, ShapeRef, SheetRef};

use crate::draw::Reader;
use crate::draw::connectors::{inherited_rows, write_route};
use crate::draw::hand::{self, MAX_ROWS};
use crate::draw::route::P;
use crate::draw::rows;

/// How far, in drawing inches, an end of a path may be from an end of its shape and still be on it.
const MET: f64 = 0.001;

/// A path to give a shape whose ends moved.
pub(crate) struct NewPath {
    at: ShapeRef,
    rows: Vec<Arc<Row>>,
    /// The rows its master gives it, which a path with fewer rows takes away.
    inherited: Option<Vec<u32>>,
}

impl NewPath {
    /// Writes the path into the shape on page `page`.
    pub(crate) fn write(self, doc: &mut Document, page: u32) {
        // A shape that went away, or has no room for the rows, keeps the path it has.
        let _ = write_route(doc, page, &self.at.path, self.rows, &self.inherited);
    }
}

/// The corners of the path of the shape at `at`, in the frame of its parent, when that path runs from its begin to its end. `None` for a path that does not, a
/// closed outline or a path that is not one of lines.
pub(crate) fn path_between_ends(reader: &Reader<'_>, at: &ShapeRef) -> Option<Vec<P>> {
    let sheet = SheetRef::Shape(at.clone());
    let corners = corners_of(reader, &sheet)?;
    let [begin, end] = ends_of(reader, &sheet);
    let met = |a: P, b: P| (a.0 - b.0).abs() <= MET && (a.1 - b.1).abs() <= MET;
    (met(*corners.first()?, begin) && met(*corners.last()?, end)).then_some(corners)
}

/// The path for the shape at `at`, whose path ran along `old` from its begin to its end, that runs between its ends as they are now. `None` for a shape whose
/// path still does, and for one whose corners cannot be followed.
pub(crate) fn follow_path(reader: &Reader<'_>, at: &ShapeRef, old: &[P]) -> Option<NewPath> {
    if path_between_ends(reader, at).is_some() {
        return None;
    }
    let sheet = SheetRef::Shape(at.clone());
    let [begin, end] = ends_of(reader, &sheet);
    let followed = hand::follow_ends(old, begin, end)?;
    let pose = reader.pose(&sheet);
    let local: Vec<P> = followed.points.iter().map(|point| pose.down(*point)).collect();
    if !local.iter().all(|point| point.0.is_finite() && point.1.is_finite()) {
        return None;
    }
    let rows = rows::rows(&rows::polyline(&local), false);
    Some(NewPath { at: at.clone(), rows, inherited: inherited_rows(reader, at) })
}

/// The corners of the first `Geometry` section of `sheet` on the frame of its parent.
fn corners_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<Vec<P>> {
    let section = SectionKey::new("Geometry", Some(0));
    let found = reader.resolver().effective_rows_within(sheet, &section, MAX_ROWS).and_then(Result::ok)?;
    let (corners, _) = hand::drawn_path(reader, sheet, &found, &reader.pose(sheet)).ok()??;
    Some(corners)
}

/// The begin and the end of `sheet`, in the frame of its parent.
fn ends_of(reader: &Reader<'_>, sheet: &SheetRef) -> [P; 2] {
    [("BeginX", "BeginY"), ("EndX", "EndY")].map(|(x, y)| (reader.number(sheet, x), reader.number(sheet, y)))
}
