//! What an end of a connector is glued to, and the ways LibreOffice leaves a shape at its points.

use std::collections::HashMap;

use diacraft_doc::{HeldGroup, Shape, ShapeRef, SheetRef};

use super::super::glue::{WHOLE_SHAPE, at_side_middles, odg_points, odg_target, odg_way};
use super::super::inner_point::odg_way_out;
use super::super::odg_glue::{Other, Target, axes_of};
use super::OdgStand;
use crate::draw::connectors::TO_PART_BASE;
use crate::draw::read::{GluedPoints, Reader};
use crate::draw::route::P;

/// What an end is glued to.
#[derive(Clone, Debug)]
pub(super) enum Glue {
    Nothing,
    /// The whole of the shape of this `ID`.
    Whole(u32, Target),
    /// A point: where it stands, and how the other end sees it.
    Point(OdgStand, Other),
}

impl Glue {
    /// What the end of the glue `end`, a shape and a `ToPart`, is glued to; `None` when that is not known.
    pub(super) fn of(
        reader: &Reader<'_>,
        paths: &HashMap<u32, ShapeRef>,
        (cache, as_near): (&mut GluedPoints, f64),
        end: Option<(u32, u32)>,
    ) -> Option<Glue> {
        let Some((id, part)) = end else { return Some(Glue::Nothing) };
        let at = paths.get(&id)?;
        if reader.is_one_d(&SheetRef::Shape(at.clone())) {
            return None;
        }
        let target = odg_target(reader, cache, id, at)?;
        if part == WHOLE_SHAPE {
            return Some(Glue::Whole(id, target));
        }
        let row = part.checked_sub(TO_PART_BASE)?;
        let shape = reader.doc().shape(at)?;
        let points = odg_points(reader, cache, id, at)?;
        let place = |row: u32| points.iter().find(|point| point.index == row).map(|point| (point.x, point.y));
        let there = place(row)?;
        let side = nearest_side(there, &target, as_near);
        let is_standard = match (place(0), place(1), place(2), place(3)) {
            (Some(a), Some(b), Some(c), Some(d)) => {
                row < 4 && !diacraft_odg::rows_are_listed_glue(shape) && at_side_middles(&reader.corners(at), [a, b, c, d])
            }
            _ => false,
        };
        let point = points.iter().find(|point| point.index == row)?;
        let direction = odg_way_out(reader, at, point).unwrap_or((point.dir_x, point.dir_y));
        let own_way = own_way(reader, (at, shape), (row, direction), side);
        let stand = OdgStand { target: id, at: there, standard_way: side.filter(|_| is_standard), own_way };
        let way = odg_way(reader, cache, id, at, &target, row, there)?;
        Some(Glue::Point(stand, Other::Glued { at: there, way, lo: target.lo, hi: target.hi }))
    }

    /// How an end on a whole shape sees this one, which is at `free` when it is glued to nothing.
    pub(super) fn seen(&self, free: impl Fn() -> Other) -> Other {
        match self {
            Glue::Point(_, seen) => *seen,
            _ => free(),
        }
    }

    pub(super) fn stand(&self) -> Option<OdgStand> {
        match self {
            Glue::Point(stand, _) => Some(*stand),
            _ => None,
        }
    }
}

/// The way out by the side of the page box of `target` that is nearest to `at`, whatever the point says of its direction. `None` when the next side is not farther by `as_near`, where LibreOffice
/// goes by the route, and for a point outside the box, which is not measured.
pub(super) fn nearest_side(at: P, target: &Target, as_near: f64) -> Option<P> {
    let (lo, hi) = (target.lo, target.hi);
    let mut sides = [(at.0 - lo.0, (-1.0, 0.0)), (hi.0 - at.0, (1.0, 0.0)), (at.1 - lo.1, (0.0, -1.0)), (hi.1 - at.1, (0.0, 1.0))];
    sides.sort_by(|a, b| a.0.total_cmp(&b.0));
    let [(near, way), (next, _), ..] = sides;
    (near > -as_near && next - near >= as_near).then_some(way)
}

/// The way out at the row `row` of the shape at `at` when a connector names it as a point of the shape's own: `side`, the nearest side's, for a point the geometry of a custom shape lists and for a
/// `draw:glue-point` that says none, whatever `direction`, the way out that the point's own direction says, is; the way it says for one that says it. `None` for one that says `horizontal` or `vertical`, and where it is not sure what a save says.
fn own_way(reader: &Reader<'_>, (at, shape): (&ShapeRef, &Shape), (row, direction): (u32, P), side: Option<P>) -> Option<P> {
    let sections = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Connection");
    let made = sections.flat_map(|section| &section.rows).find(|made| made.ix == Some(row));
    let held = made.and_then(|made| made.ext.get()).and_then(|ext| ext.odf.held.as_ref()).filter(|held| held.group == HeldGroup::Glue);
    let said = held.and_then(|held| held.attrs.get("draw:escape-direction"));
    let axis = one_axis(direction);
    let stands_as_drawn = || reader.vector_to_page(at, (1.0, 0.0)) == (1.0, 0.0) && reader.vector_to_page(at, (0.0, 1.0)) == (0.0, 1.0);
    if held.is_some() {
        return match axis {
            // The box of an arc's points and of a caption's is not measured, so the way of such a shape turned is known only where the file says the same.
            Some(way) => axis.filter(|_| said == Some(word(way)) || stands_as_drawn()),
            None => side.filter(|_| !matches!(said, Some("horizontal" | "vertical"))),
        };
    }
    let is_on_an_axis = direction.0.abs().min(direction.1.abs()) <= 1.0e-9;
    if axis.is_none() || axis == side || !is_on_an_axis || diacraft_odg::lists_glue_points(shape) {
        return side;
    }
    axis.filter(|_| shape.has_members() && stands_as_drawn())
}

/// `draw:escape-direction` for a way out.
fn word(way: P) -> &'static str {
    if way.1 > 0.5 {
        "up"
    } else if way.0 > 0.5 {
        "right"
    } else if way.1 < -0.5 {
        "down"
    } else {
        "left"
    }
}

/// The axis of the page nearest `direction`; `None` when two are as near.
fn one_axis(direction: P) -> Option<P> {
    match axes_of(direction) {
        [Some(way), None] => Some(way),
        _ => None,
    }
}
