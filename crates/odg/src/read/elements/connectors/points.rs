//! The point helpers of a glue point: the outline extent's page coordinates, the held element of a row, the markup of a shape without its glue points, and where an element's words put its point.

use std::sync::Arc;

use diacraft_doc::{Cell, Passthrough, RawAttrs, RawNode, Row};

use super::{Boxed, HUNDREDTHS_PER_INCH, Linear, Place, Pos, Side, aligned, placed, pos};
use crate::error::OdgError;
use crate::ext::connects::glue_way::cells_for;
use crate::read::Reader;
use crate::read::cost;
use crate::read::values::cells::{self, plain};
use crate::read::values::names::{Attrs, Ns};

pub(super) fn on_page(place: Place, flip: (bool, bool), p: (f64, f64)) -> (Linear, Linear) {
    // A point of the outline (shares) about the pin, on the page, as sums of the size.
    let (s, c) = place.sin_cos();
    let (fx, fy) = (if flip.0 { -1.0 } else { 1.0 }, if flip.1 { -1.0 } else { 1.0 });
    let (x, y) = (Linear { w: (p.0 - 0.5) * fx, ..Linear::ZERO }, Linear { h: (p.1 - 0.5) * fy, ..Linear::ZERO });
    (x.times(c).plus(y.times(-s)), x.times(s).plus(y.times(c)))
}

pub(super) fn values(place: Place, flip: (bool, bool), size: (f64, f64), p: (f64, f64)) -> (f64, f64) {
    // The page coordinates of a point (shares), at this size, for the turning points of a curve.
    let (x, y) = on_page(place, flip, p);
    (x.at(size), y.at(size))
}

pub(super) fn take_point(place: Place, flip: (bool, bool), size: (f64, f64), best: &mut Option<[(f64, Linear); 4]>, p: (f64, f64)) {
    let (x, y) = on_page(place, flip, p);
    let (vx, vy) = (x.at(size), y.at(size));
    if !(vx.is_finite() && vy.is_finite()) {
        return;
    }
    let b = best.get_or_insert([(vx, x), (vx, x), (vy, y), (vy, y)]);
    if vx < b[0].0 {
        b[0] = (vx, x);
    }
    if vx > b[1].0 {
        b[1] = (vx, x);
    }
    if vy < b[2].0 {
        b[2] = (vy, y);
    }
    if vy > b[3].0 {
        b[3] = (vy, y);
    }
}

/// Puts the direction of a glue point after its `X` and `Y` in `cells`: the one its way out gives a point there on a shape of `size` ([`cells_for`]). None for a point that says no way.
pub(super) fn put_direction(cells: &mut Vec<(&'static str, Cell)>, attrs: &Attrs<'_>, place: Place, size: (f64, f64)) {
    let Some(way) = glue_direction(attrs, place) else { return };
    let at = |axis: usize| cells.get(axis).and_then(|(_, cell)| cell.value.as_ref()?.number()).unwrap_or(f64::NAN);
    let (dx, dy) = cells_for((at(0), at(1)), size, way);
    cells.push(("DirX", plain(dx)));
    cells.push(("DirY", plain(dy)));
}

fn glue_direction(attrs: &Attrs<'_>, place: Place) -> Option<(f64, f64)> {
    let direction = match attrs.peek(Ns::Draw, "escape-direction") {
        Some("left") => Some((-1.0, 0.0)),
        Some("right") => Some((1.0, 0.0)),
        Some("up") => Some((0.0, 1.0)),
        Some("down") => Some((0.0, -1.0)),
        _ => None,
    };
    // The way out is the page's own direction on a shape whose box LibreOffice measures ([`Place`]): taken back through the turn and the flips. A kind that was not
    // measured keeps it in its own frame.
    direction.map(|d| if place.boxed == Boxed::Own { d } else { place.local_direction(d) })
}

/// The formulas of `X` and `Y` of the row that a connection point `x` and `y` percent from the middle of its shape makes (`y` down).
pub(crate) fn by_percent(x: f64, y: f64) -> (String, String) {
    let n = |v: f64| cells::number(v).text().to_owned();
    (format!("Width*(0.5+{}/100)", n(x)), format!("Height*(0.5-{}/100)", n(y)))
}

pub(super) fn hold_glue_point(r: &mut Reader<'_>, attrs: &Attrs<'_>, made: &mut Arc<Row>) -> Result<(), OdgError> {
    // The glue point's element, held exactly beside the row it made (Glue): its attributes as written (the escape direction, `draw:align`, a position as a percentage or a
    // length), stamped by the row, whole. The element stays in the shape's kept markup, where the splice writer reads it. Charged before it is made.
    let (items, bytes) = attrs.iter().fold((0usize, 0usize), |(i, b), a| (i.saturating_add(2), b.saturating_add(a.name.len() + a.value.len())));
    r.take_items(cost::EXT_ROW.saturating_add(items))?;
    r.take_bytes(bytes)?;
    if let Some(row) = Arc::get_mut(made) {
        let held = diacraft_doc::Held {
            group: diacraft_doc::HeldGroup::Glue,
            stamp: Some(diacraft_doc::stamp_row(row)),
            attrs: RawAttrs::from_pairs(attrs.iter().map(|a| (a.name, a.value))),
            kept: Passthrough::new(),
        };
        row.ext.make_mut().odf.held = Some(held);
    }
    Ok(())
}

/// `kept` without the glue points of a group.
pub(in crate::read) fn without_points(kept: &Passthrough) -> Passthrough {
    let mut out = Passthrough::new();
    for placed in kept.iter() {
        if !matches!(&placed.node, RawNode::Element(e) if e.name.rsplit_once(':').map_or(&*e.name, |(_, local)| local) == "glue-point") {
            out.push(placed.after, placed.node.clone());
        }
    }
    out
}

/// Where a `draw:glue-point` whose `svg:x`, `svg:y` and `draw:align` say `x`, `y` and `align` is on a shape of `size` that stands as `place` says: inches from the bottom left of the shape's own
/// frame, as [`super::glue_point_row`] reads it. `None` for a position it cannot read. The writer asks it whether an element it is about to write gives the row back.
pub(crate) fn place_said((x, y, align): (&str, &str, Option<&str>), size: (f64, f64), place: Place) -> Option<(f64, f64)> {
    match (pos(Some(x))?, pos(Some(y))?) {
        (Pos::Percent(x), Pos::Percent(y)) => Some((size.0 * (0.5 + x / 100.0), size.1 * (0.5 - y / 100.0))),
        (Pos::Length(x), Pos::Length(y)) => {
            // A shape whose box is not measured is read in its own frame, as one square on the page is.
            let place = if place.is_own() { Place { angle: 0.0, flip: (false, false), boxed: Boxed::Frame } } else { place };
            let (xy, sides) = match align {
                None => ((x.inches * HUNDREDTHS_PER_INCH, y.inches * HUNDREDTHS_PER_INCH), None),
                Some(word) => ((x.inches, y.inches), Some(aligned(word))),
            };
            let (across, up) = placed(place, size, xy, sides);
            Some((across.at(size), up.at(size)))
        }
        _ => None,
    }
}

/// The side or corner of the box `draw:align` names, as steps from the box's middle on the page: 1 is right and up, -1 is left and down, 0 is the middle.
pub(crate) fn side_steps(word: &str) -> (f64, f64) {
    let (across, down) = aligned(word);
    let step = |side: Side| match side {
        Side::Start => -1.0,
        Side::Middle => 0.0,
        Side::End => 1.0,
    };
    // The axis `draw:align` counts along runs down the page.
    (step(across), 0.0 - step(down))
}
