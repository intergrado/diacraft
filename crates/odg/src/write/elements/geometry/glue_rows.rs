//! The rows of a shape's `Connection` section as glue points, each with its number.
//!
//! A `draw:glue-point` element names its row by its id, so the numbers may leave gaps: a file whose shape has one point of the id 5 gives the rows 0 to 3 and 5. A geometry's own list
//! (`draw:glue-points`) names a row by its place in the list, and can say only rows numbered from 0 with none missing ([`in_a_list`]).

use diacraft_doc::{Cell, Sheet};

use super::{GluePoint, MOST_GLUE_POINTS, Size, number, share_of};
use crate::ext::connects::glue_way::way_out;
use crate::write::elements::deletions::rows_left;
use crate::write::elements::drawn_frame::backward;

/// A connection point and the number (`IX`) of its row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlueRow {
    pub row: usize,
    pub point: GluePoint,
}

/// The rows of the shape's `Connection` section as glue points, in the order of their numbers, the deleted rows left out: `None` when it has none, has more than [`MOST_GLUE_POINTS`], the
/// numbers do not rise from row to row, or a row holds a coordinate that is no number (see [`glue_share`]).
pub(crate) fn glue_rows_of(sheet: &Sheet) -> Option<Vec<GlueRow>> {
    let drawn = backward(sheet);
    let sheet = drawn.as_ref().unwrap_or(sheet);
    let section = rows_left(sheet.sections.iter().find(|s| s.name.as_str() == "Connection" && !s.del)?);
    if section.rows.is_empty() || section.rows.len() > MOST_GLUE_POINTS {
        return None;
    }
    let size = Size::of(sheet);
    let mut out: Vec<GlueRow> = Vec::with_capacity(section.rows.len());
    for row in &section.rows {
        let ix = usize::try_from(row.ix?).ok()?;
        if out.last().is_some_and(|before| before.row >= ix) {
            return None;
        }
        let x = glue_share(row.cells.get("X"), "Width", size.w)?;
        // A line has a length and no height: a place on it is at the middle of its height, which has no length to say it in.
        let on_the_line = size.w.is_some() && size.h.is_none() && number(row, "Y") == Some(0.0);
        let y = if on_the_line { 0.5 } else { glue_share(row.cells.get("Y"), "Height", size.h)? };
        let cells = (number(row, "DirX").unwrap_or(0.0), number(row, "DirY").unwrap_or(0.0));
        let (w, h) = (size.w.unwrap_or(0.0), size.h.unwrap_or(0.0));
        let way = (cells != (0.0, 0.0)).then(|| way_out((x * w, y * h), (w, h), cells));
        out.push(GlueRow { row: ix, point: GluePoint { x, y, way } });
    }
    Some(out)
}

/// [`glue_rows_of`] as the points alone: `None` when the rows are not numbered `IX` 0, 1, 2, ... in order, so that a list of them says another number for one.
pub(crate) fn glue_points_of(sheet: &Sheet) -> Option<Vec<GluePoint>> {
    in_a_list(&glue_rows_of(sheet)?)
}

/// The points of `rows` in order, when their numbers are their places from 0.
pub(crate) fn in_a_list(rows: &[GlueRow]) -> Option<Vec<GluePoint>> {
    rows.iter().enumerate().map(|(at, row)| (row.row == at).then_some(row.point)).collect()
}

/// The point of the row numbered `row` among `rows`, whose numbers rise.
pub(crate) fn point_of(rows: &[GlueRow], row: usize) -> Option<&GluePoint> {
    rows.binary_search_by_key(&row, |r| r.row).ok().and_then(|at| rows.get(at)).map(|r| &r.point)
}

/// Whether the rows 0 to `first` - 1 are all there: the ones that are no element (the four standard points and the ones a geometry lists), which a read of the file gives back whatever the
/// save writes.
pub(crate) fn begins_with(rows: &[GlueRow], first: usize) -> bool {
    first.checked_sub(1).is_none_or(|last| rows.get(last).is_some_and(|row| row.row == last))
}

/// A glue point's coordinate as a share of the frame: the share its formula says (`0`, `Width`, `Width*k`), or, for any other cell, **its value** over the shape's size along the axis
/// (a point a doubling put on a curve is `PNTX(POINTALONGPATH(...))`, a point on a straight edge of a shape whose corners are lengths is a length, and another program keeps such a point where
/// it stands, not by the formula; the formula rides in DiaCraft's data and the value is where the glue point is). `None` when the value is no number or the size no length.
fn glue_share(cell: Option<&Cell>, axis: &str, size: Option<f64>) -> Option<f64> {
    share_of(cell, axis).or_else(|| {
        let value = cell?.value.as_ref()?.number().filter(|n| n.is_finite())?;
        size.map(|s| value / s).filter(|share| share.is_finite())
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/glue_rows/tests.rs"]
mod tests;
