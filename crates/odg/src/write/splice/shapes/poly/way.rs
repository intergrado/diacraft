//! The way of the pen over the page along the one outline of a shape.

use diacraft_doc::{Sheet, connector_block};
use diacraft_geom::is_closed;
use diacraft_geom::kurbo::Point;

use super::super::route::Seg;
use super::{drawn_section, frame_size, outline_rows, plain_flags};
use crate::read::Affine;
use crate::write::elements::deletions::rows_left;
use crate::write::elements::own;

/// The way of the pen, before it is settled whether it closes an area ([`super::finish_outline`]).
pub(super) struct Way {
    pub(super) segs: Vec<Seg>,
    /// The section says that it fills, and the way closes an area or the shape shows a fill: an open line with no fill encloses nothing that a flag could say more of.
    pub(super) fills: bool,
    /// The first point and the last, in the shape's own frame.
    pub(super) first: Point,
    pub(super) pen: Point,
    pub(super) closed: bool,
    pub(super) whole_ellipse: bool,
}

impl Way {
    /// The way along the outline of `sheet`. `None` where [`super::outline_of`] has none, but for an outline that fills and does not close.
    pub(super) fn of(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Way> {
        let section = &*rows_left(drawn_section(sheet)?);
        let may_fill = plain_flags(section)?;
        let map = own::compose(outer, &own::local_to_parent(sheet)?);
        let size = frame_size(sheet)?;
        *steps = steps.saturating_add(section.rows.len() as u64);
        let mut segs: Vec<Seg> = Vec::new();
        segs.try_reserve(section.rows.len()).ok()?;
        let in_pairs = connector_block::outline_section(sheet).is_some();
        let (first, pen, closed, whole_ellipse) = outline_rows(section, in_pairs, size, &map, &mut segs, steps)?;
        let fills = may_fill && (closed || is_closed(first, pen) || shows_a_fill(sheet));
        Some(Way { segs, fills, first, pen, closed, whole_ellipse })
    }
}

/// Whether the shape is not known to have no fill: a sheet that says nothing of it may have one from its style.
fn shows_a_fill(sheet: &Sheet) -> bool {
    sheet.cell("FillPattern").and_then(|cell| cell.value.as_ref()?.number()) != Some(0.0)
}

/// The segments that the pen draws along the one outline of `sheet`, on the page, whether they enclose an area or not. `None` for one that is not shown, and for rows this writer does not say.
pub(crate) fn way_of(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Vec<Seg>> {
    Way::of(sheet, outer, steps).map(|way| way.segs)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/poly/way/tests.rs"]
mod tests;
