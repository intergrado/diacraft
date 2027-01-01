//! Which cell of a table lies under a point of its page, however the table is turned, flipped or grouped.

use diacraft_doc::{Document, MemberMark, TableMark};

use super::geometry::number;
use crate::draw::{page_index, shape_corners};

/// The `ID` of the cell of the table `table` of `page` that holds `point`, a place on the page in drawing units; `None` for a point outside the table, or a shape that is no table. A cell over
/// several places is one cell.
pub fn table_cell_at(doc: &Document, page: u32, table: u32, point: (f64, f64)) -> Option<u32> {
    let at = page_index::find_shape(doc, page, table)?;
    let group = doc.shape(&at)?;
    group.ext.get().and_then(|data| TableMark::of(&data.odf))?;
    let [x, y] = local(&shape_corners(doc, page, table)?, point, [number(group, "Width"), number(group, "Height")])?;
    let found = group.children.iter().find(|member| {
        if !matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Cell(_))) {
            return false;
        }
        let (left, bottom) = (number(member, "PinX") - number(member, "LocPinX"), number(member, "PinY") - number(member, "LocPinY"));
        (left..=left + number(member, "Width")).contains(&x) && (bottom..=bottom + number(member, "Height")).contains(&y)
    })?;
    Some(found.id)
}

/// The point of the page `point` in the frame of the box of `size` whose corners on the page are `corners`, from its lower left corner; `None` outside the box.
fn local(corners: &[(f64, f64); 4], point: (f64, f64), size: [f64; 2]) -> Option<[f64; 2]> {
    let [origin, right, _, up] = *corners;
    let across = (right.0 - origin.0, right.1 - origin.1);
    let along = (up.0 - origin.0, up.1 - origin.1);
    let to = (point.0 - origin.0, point.1 - origin.1);
    let det = across.0 * along.1 - across.1 * along.0;
    if !det.is_finite() || det.abs() <= f64::EPSILON {
        return None;
    }
    let u = (to.0 * along.1 - to.1 * along.0) / det;
    let v = (across.0 * to.1 - across.1 * to.0) / det;
    let inside = |share: f64| (-1e-9..=1.0 + 1e-9).contains(&share);
    (inside(u) && inside(v)).then_some([u * size[0], v * size[1]])
}
