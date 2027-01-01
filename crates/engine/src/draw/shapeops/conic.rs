//! Part of an ellipse, for Trim: whether the points of a piece lie on it, and the row that draws the piece on it.

use std::f64::consts::TAU;

use diacraft_geom::rules::MAX_ELLIPTICAL_RATIO;
use diacraft_geom::{circular_arc, elliptical_arc};
use kurbo::{CubicBez, ParamCurve as _, Point, Size, Vec2};

use super::MERGE;
use super::carry::CRow;
use super::runs::{Run, Seg};
use crate::draw::pen::edit::end_of;

/// How near a point of a piece lies to its arc: an end that Trim moved onto another path lies within [`MERGE`] of it, and the cubics that draw an arc
/// lie nearer still.
const NEAR: f64 = 2.0 * MERGE;

/// Part of an ellipse, or all of it: the point at `t` is `centre + u cos t + v sin t`, from `start` through `sweep` radians.
#[derive(Clone, Copy, Debug)]
pub(super) struct Conic {
    centre: Point,
    u: Vec2,
    v: Vec2,
    start: f64,
    sweep: f64,
    /// `C` and `D` of an `EllipticalArcTo` row on this ellipse: the angle of one axis, and its length over the other's.
    angle: f64,
    ratio: f64,
    /// The box round the whole ellipse, which a point is held against first.
    low: Point,
    high: Point,
}

impl Conic {
    /// `None` for what draws no ellipse (two half-diameters along one line) and for one that no row can say (a ratio past the most a row holds).
    fn new(centre: Point, (u, v): (Vec2, Vec2), (start, sweep): (f64, f64), (angle, ratio): (f64, f64)) -> Option<Conic> {
        let reach = Vec2::new(u.x.hypot(v.x), u.y.hypot(v.y));
        let drawn = u.cross(v) != 0.0 && ratio.is_finite() && ratio > 0.0 && ratio <= MAX_ELLIPTICAL_RATIO;
        drawn.then_some(Conic { centre, u, v, start, sweep, angle, ratio, low: centre - reach, high: centre + reach })
    }

    fn point(&self, t: f64) -> Point {
        self.centre + self.u * t.cos() + self.v * t.sin()
    }

    /// The `t` of the point of the ellipse that `p` is, or that lies the way `p` does in the circle the ellipse is an image of.
    fn parameter(&self, p: Point) -> f64 {
        let from_centre = p - self.centre;
        let area = self.u.cross(self.v);
        (self.u.cross(from_centre) / area).atan2(from_centre.cross(self.v) / area)
    }

    /// Whether `p` is a point of this arc, to within [`NEAR`].
    fn holds(&self, p: Point) -> bool {
        if p.x < self.low.x - NEAR || p.y < self.low.y - NEAR || p.x > self.high.x + NEAR || p.y > self.high.y + NEAR {
            return false;
        }
        let t = self.parameter(p);
        if p.distance(self.point(t)) <= NEAR {
            let round = ((t - self.start) * self.sweep.signum()).rem_euclid(TAU);
            let slack = NEAR / self.u.hypot().min(self.v.hypot());
            round <= self.sweep.abs() + slack || round >= TAU - slack
        } else {
            false
        }
    }
}

/// The angle and the ratio of the axes of the ellipse with the conjugate half-diameters `u` and `v`, as an `EllipticalArcTo` row says them: 0 and 1
/// for a circle.
fn axes(u: Vec2, v: Vec2) -> (f64, f64) {
    // The `t` at which the point is farthest from the centre, or nearest: an end of one axis. The other axis is a quarter turn of `t` on.
    let t = 0.5 * (2.0 * u.dot(v)).atan2(u.hypot2() - v.hypot2());
    let (one, other) = (u * t.cos() + v * t.sin(), v * t.cos() - u * t.sin());
    let ratio = one.hypot() / other.hypot();
    if (ratio - 1.0).abs() <= 1.0e-9 { (0.0, 1.0) } else { (one.atan2(), ratio) }
}

/// The arcs among the rows of one section, in the frame the rows are in: each `ArcTo` and `EllipticalArcTo` that draws an arc and not its chord, and each
/// `Ellipse`.
pub(super) fn conics_of(carried: &[CRow]) -> Vec<Conic> {
    let mut found = Vec::new();
    let mut pen: Option<Point> = None;
    for row in carried {
        match (row, pen) {
            (&CRow::Arc { to, bow }, Some(from)) => {
                if let Ok(arc) = circular_arc(from, to, bow, Size::ZERO) {
                    let spokes = (Vec2::new(arc.radius, 0.0), Vec2::new(0.0, arc.radius));
                    found.extend(Conic::new(arc.center, spokes, (arc.start_angle, arc.sweep), (0.0, 1.0)));
                }
            }
            (&CRow::EllipticalArc { to, mid, angle, ratio }, Some(from)) => {
                if let Ok(arc) = elliptical_arc(from, mid, to, angle, ratio) {
                    let (sin, cos) = arc.rotation.sin_cos();
                    let spokes = (Vec2::new(cos, sin) * arc.radii.x, Vec2::new(-sin, cos) * arc.radii.y);
                    found.extend(Conic::new(arc.center, spokes, (arc.start_angle, arc.sweep), (angle, ratio)));
                }
            }
            (&CRow::Ellipse { centre, first, second }, _) => {
                let (u, v) = (first - centre, second - centre);
                found.extend(Conic::new(centre, (u, v), (0.0, TAU), axes(u, v)));
            }
            _ => {}
        }
        // An `Ellipse` leaves no pen.
        pen = end_of(row);
    }
    found
}

/// Points of what `run` draws, for a run that is all curve: both ends and the quarters of each of its cubics. `None` for a run with a straight segment or
/// an arc of Fit Curve's, and for one that draws nothing. A segment shorter than [`MERGE`] draws nothing and is not counted.
fn points_of(run: &Run) -> Option<Vec<Point>> {
    let mut pen = run.start;
    let mut found = Vec::new();
    for seg in &run.segs {
        let end = seg.end();
        match *seg {
            Seg::Cubic(a, b, _) if [a, b, end].iter().any(|p| pen.distance(*p) > MERGE) => {
                let cubic = CubicBez::new(pen, a, b, end);
                found.extend([0.0, 0.25, 0.5, 0.75, 1.0].map(|t| cubic.eval(t)));
            }
            Seg::Line(_) if pen.distance(end) > MERGE => return None,
            Seg::Arc { .. } => return None,
            _ => {}
        }
        pen = end;
    }
    (!found.is_empty()).then_some(found)
}

/// The row from where `run` begins to where it ends, when the whole run lies on one of `conics` and is open: an `EllipticalArcTo` of that ellipse through
/// the point half-way round, which keeps the bow.
pub(super) fn row_along(run: &Run, conics: &[Conic]) -> Option<CRow> {
    if run.closed() || conics.is_empty() {
        return None;
    }
    let points = points_of(run)?;
    // The middle of the first cubic: a point strictly inside the run, which says which way round it goes.
    let via = *points.get(2)?;
    let of = conics.iter().find(|conic| points.iter().all(|p| conic.holds(*p)))?;
    let (from, to) = (run.start, run.end());
    let start = of.parameter(from);
    let round = |p: Point, way: f64| ((of.parameter(p) - start) * way).rem_euclid(TAU);
    let way = if round(via, 1.0) < round(to, 1.0) { 1.0 } else { -1.0 };
    let mid = of.point(start + way * round(to, way) / 2.0);
    Some(CRow::EllipticalArc { to, mid, angle: of.angle, ratio: of.ratio })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/conic/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/shapeops/conic/kani_proofs.rs"]
mod kani_proofs;
