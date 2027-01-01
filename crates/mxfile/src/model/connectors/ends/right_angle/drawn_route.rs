//! The route draw.io draws for an `orthogonalEdgeStyle` connector whose two ends float on boxes (S-R58 points 1, 4 and 5), for a writer that
//! asks whether draw.io would draw the route it holds.

use super::body::Body;
use super::{Terminal, Way, orth, segments};
use crate::model::connectors::ends::sides;
use crate::model::connectors::perimeter::{Outline, Rim, Xf};
use crate::read::geom::{Pt, Rect};

/// How far out of line, in px, the two ends of a route of one leg may be: what a file's two decimals leave.
const ONE_LEG: f64 = 0.01;

/// A box that an end of a connector floats on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndBox {
    /// Where the box is before its turn, in px of the page with y down.
    pub rect: Rect,
    /// Its turn about its middle, in degrees clockwise.
    pub rotation: f64,
}

/// The route from the box `source` to the box `target` through `waypoints`: the source's end, the bends and the target's end. With no waypoint the rules say where the ends are
/// and not where the bends are, so the answer is the route of one leg, or `None` for two ends that are not in line with each other or whose leg would run back into the source.
pub fn orthogonal_route(source: EndBox, target: EndBox, waypoints: &[Pt]) -> Option<Vec<Pt>> {
    let (source, target) = (body(source), body(target));
    let (from, to) = (floating(source), floating(target));
    if waypoints.is_empty() {
        let [out, into] = orth::free_sides(&[from, to]);
        return one_leg(source, target, out, into);
    }
    let bends = segments::bends(&from, &to, waypoints, false);
    let aimed = |shape: Body, toward: Pt| shape.xf.to_page(plain(shape).meet(shape.xf.to_local(toward)));
    // The target aims at the last bend and the source at the first; with none left, the target aims at the source's centre and the source at the target's end.
    let end = aimed(target, bends.last().copied().unwrap_or(source.routing_centre));
    let begin = aimed(source, bends.first().copied().unwrap_or(end));
    Some(std::iter::once(begin).chain(bends).chain(std::iter::once(end)).collect())
}

/// The route of one leg from the side `out` of `source` to the side `into` of `target`, each end in line with its shape's centre.
fn one_leg(source: Body, target: Body, out: Way, into: Way) -> Option<Vec<Pt>> {
    let on_side = |shape: Body, side: Way| shape.xf.to_page(sides::point(shape.xf, &plain(shape), side.bit(), shape.xf.centre));
    let (begin, end) = (on_side(source, out), on_side(target, into));
    let (across, down) = (end.x - begin.x, end.y - begin.y);
    let (along, aside) = match out {
        Way::Right => (across, down),
        Way::Left => (-across, down),
        Way::Down => (down, across),
        Way::Up => (-down, across),
    };
    (along > 0.0 && aside.abs() <= ONE_LEG).then(|| vec![begin, end])
}

/// The box of an end with no spacing, its ends level and upright unless it is turned by no quarter turn.
fn plain(shape: Body) -> Rim {
    let turn = shape.xf.rotation.rem_euclid(90.0);
    Rim::new(Outline::Rect, (shape.xf.w, shape.xf.h), (0.0, 0.0), !(1.0e-9..=90.0 - 1.0e-9).contains(&turn))
}

/// Where the box of an end is, its routing centre its middle.
fn body(EndBox { rect, rotation }: EndBox) -> Body {
    let centre = rect.centre();
    Body { xf: Xf { centre, w: rect.width, h: rect.height, rotation, flip: (false, false) }, rect, routing_centre: centre }
}

/// The end that floats on `shape`.
fn floating(shape: Body) -> Terminal {
    Terminal { shape: Some(shape), floating: true, at: shape.xf.centre }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/mxfile/src/model/connectors/ends/right_angle/drawn_route/tests.rs"]
mod tests;
