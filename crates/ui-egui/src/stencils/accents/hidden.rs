//! The lines a face of a drawing hides: a tile fills no part, so what stands behind the front of a block would run across it.

use super::super::Figure;
use super::super::drawing::{Drawing, Part, Slot};
use super::super::outside::outside;
use super::{Accents, ROOM};
use crate::edit::geom::{P, bounds_of, distance, inside_polygon, near_polyline};
use crate::edit::scene::Cover;

/// The least share of the drawing's box that the box of a face takes up: a smaller part, a label on a line or a button of a panel, has its place in the picture as it is.
const FRONT: f64 = 0.5;
/// How far inside the edge of a face a line runs across it, and the least length of such lines for them to be left out, in points of the tile: two parts that share an edge hide nothing, and a corner
/// that is seen through a face is no fault.
const DEEP: f64 = 1.2;
const LEAST: f64 = 6.0;
/// The most points of a drawing whose hidden lines are looked for, and the most places each straight piece of a line is asked at.
const MOST_POINTS: usize = 1_000;
const MOST_PLACES: u32 = 32;

/// Leaves out of the outlines of `figure`, which are drawn as `accents` says, the stretches of lines that a front of `drawing` hides: a closed part that the page fills with an opaque colour and draws a
/// line round, and that takes up [`FRONT`] of the drawing. What the page paints after it stands before it and stays, and so do the other paths of its own shape: the page fills them all and then draws
/// their lines.
pub(super) fn leave_out(accents: &mut Accents, drawing: &Drawing<'_>, figure: &Figure) {
    if drawing.parts.iter().map(|part| part.path.len()).fold(0_usize, usize::saturating_add) > MOST_POINTS {
        return;
    }
    let (_, (w, h)) = figure.shown();
    // The length of a point of the tile, in units of the figure.
    let point = w.max(h) / ROOM;
    let fronts: Vec<(usize, &Vec<P>)> = (0..drawing.parts.len()).filter_map(|at| Some((at, front(drawing, figure, at)?))).collect();
    for (at, face) in fronts {
        let is_of_another = |part: &&Part<'_>| drawing.parts.get(at).is_some_and(|front| !std::ptr::eq(front.item, part.item));
        let behind = drawing.parts.iter().take(at).filter(is_of_another);
        let cut: Vec<(Slot, Vec<Vec<P>>, f64)> = behind.filter_map(|part| cut_by(accents, figure, part, face, point)).collect();
        if cut.iter().map(|(_, _, hidden)| hidden).sum::<f64>() < LEAST * point {
            continue;
        }
        for (slot, pieces, _) in cut {
            match slot {
                Slot::Area(area) => put(&mut accents.bridged, area, pieces),
                Slot::Line(line) => put(&mut accents.retraced, line, pieces),
                Slot::Unseen | Slot::Point => {}
            }
        }
    }
}

/// The ring of the part `at` of `drawing` in its figure, if the part is a front.
fn front<'f>(drawing: &Drawing<'_>, figure: &'f Figure, at: usize) -> Option<&'f Vec<P>> {
    let part = drawing.parts.get(at)?;
    let Slot::Area(area) = part.slot else { return None };
    let is_opaque = !part.item.dress.see_through && matches!(part.item.dress.cover, Cover::Solid(_));
    let (ring, _) = figure.areas.get(area)?;
    let ((lo, hi), (w, h)) = (bounds_of(ring)?, figure.aspect);
    let takes_up = (hi.0 - lo.0) * (hi.1 - lo.1) >= FRONT * w * h;
    (part.filled && part.ink.line && is_opaque && takes_up && !is_pierced(drawing, at)).then_some(ring)
}

/// Whether the part `at` may be the rim of a hole, or have one: the part before or after it is of the same shape, and one of the two lies in the box of the other.
fn is_pierced(drawing: &Drawing<'_>, at: usize) -> bool {
    let holds = |outer: &Part<'_>, inner: &Part<'_>| {
        std::ptr::eq(outer.item, inner.item)
            && bounds_of(outer.path)
                .zip(bounds_of(inner.path))
                .is_some_and(|(a, b)| a.0.0 <= b.0.0 && a.0.1 <= b.0.1 && a.1.0 >= b.1.0 && a.1.1 >= b.1.1)
    };
    let part = |at: Option<usize>| at.and_then(|at| drawing.parts.get(at));
    let Some(own) = part(Some(at)) else { return false };
    part(at.checked_sub(1)).is_some_and(|before| holds(before, own)) || part(at.checked_add(1)).is_some_and(|after| holds(own, after))
}

/// The place of `part`, the pieces of its outline that `face` leaves in sight, and the length that runs across the face, in units of the figure, of which `point` make a point of the tile. `None` where
/// nothing does.
fn cut_by(accents: &Accents, figure: &Figure, part: &Part<'_>, face: &[P], point: f64) -> Option<(Slot, Vec<Vec<P>>, f64)> {
    let drawn = match part.slot {
        Slot::Area(area) => accents.outline_of_area(area, &figure.areas.get(area)?.0),
        Slot::Line(line) => accents.outline_of_line(line, figure.lines.get(line)?),
        Slot::Unseen | Slot::Point => return None,
    };
    let across = drawn.iter().flat_map(|piece| piece.iter().zip(piece.iter().skip(1))).map(|(a, b)| length_across(*a, *b, face, point)).sum::<f64>();
    (across > 0.0).then(|| (part.slot, drawn.iter().flat_map(|piece| outside(piece, face)).collect(), across))
}

/// How much of the straight piece from `a` to `b` runs across `face`, more than [`DEEP`] inside its edge.
fn length_across(a: P, b: P, face: &[P], point: f64) -> f64 {
    let long = distance(a, b);
    let places = (long / point).ceil().clamp(1.0, f64::from(MOST_PLACES)) as u32;
    let share = |place: u32| (f64::from(place) + 0.5) / f64::from(places);
    let at = |place: u32| (a.0 + (b.0 - a.0) * share(place), a.1 + (b.1 - a.1) * share(place));
    let is_across = |p: P| inside_polygon(face, p) && !near_polyline(face, true, p, DEEP * point);
    f64::from((0..places).map(at).fold(0_u32, |found, p| found.saturating_add(u32::from(is_across(p))))) * long / f64::from(places)
}

/// Puts `pieces` for the path at `at` among `all`, which is in the order of the places.
fn put(all: &mut Vec<(usize, Vec<Vec<P>>)>, at: usize, pieces: Vec<Vec<P>>) {
    match all.binary_search_by_key(&at, |(place, _)| *place) {
        Ok(found) => {
            if let Some(known) = all.get_mut(found) {
                known.1 = pieces;
            }
        }
        Err(before) => all.insert(before, (at, pieces)),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/accents/hidden/tests.rs"]
mod tests;
