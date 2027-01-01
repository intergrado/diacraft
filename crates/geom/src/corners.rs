//! Rounded corners.
//!
//! A `Rounding` above 0 turns each corner of an outline into an arc of that radius, tangent to both sides (a circular arc, between
//! two straight sides at a right angle its ends the radius from the corner). A side is straight or curved. It applies to the outline for the
//! stroke and the fill alike. The radius is in drawing units, so it is applied in the shape's own frame, before the page's scale.
//!
//! A corner whose sides are shorter than the radius needs is rounded as far as half of the shorter side allows, measured along a curved one,
//! so neighbouring corners never overlap. The first and the last point of an open path are no corners. Where two sides run on into each
//! other there is no corner, and beside a curve one that turns by less than 10 degrees stays too; between two straight sides every turn
//! counts. A corner beside a curve for which no circle is found that touches both sides stays sharp (`touching.rs`).
//!
//! An outline of straight sides alone is rounded here, one that holds a curve in `outline.rs`.

mod arm;
mod outline;
mod sides;
mod touching;

pub use outline::{CutCorner, Stretch, arc_segments, cut_corners, stretches};

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use kurbo::{BezPath, PathEl, Point, Vec2};

use outline::Outline;

/// A side shorter than this, in the units of the path, is no side: the points of a repeated row.
const NO_LENGTH: f64 = 1.0e-12;

/// The arc that rounds one corner: from `a`, on the edge into it, to `b`, on the edge out of it.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub a: Point,
    pub b: Point,
    pub center: Point,
    pub radius: f64,
    /// How far the path turns along the arc, in radians: up to a half turn between two straight sides, and beside a curve it may be more.
    pub turn: f64,
    /// Whether it turns to the left.
    left: bool,
    /// The control points of the one cubic that draws the arc between two straight sides, which run along the sides toward the corner. An arc beside a curve has none: it is drawn in pieces.
    controls: Option<(Point, Point)>,
}

impl Corner {
    /// The angle from `a` to `b` as seen from the middle, in radians: positive to the left.
    pub fn sweep(&self) -> f64 {
        let (from, to) = (self.a - self.center, self.b - self.center);
        let short = from.cross(to).atan2(from.dot(to));
        if self.left == (short > 0.0) { short } else { short - TAU.copysign(short) }
    }

    /// Draws the arc on the path, whose end is at `a`.
    pub fn draw(&self, out: &mut BezPath) {
        if let Some((ca, cb)) = self.controls {
            out.curve_to(ca, cb, self.b);
            return;
        }
        let sweep = self.sweep();
        // One cubic follows a quarter of a circle to 0.03 % of its radius.
        let pieces = if sweep.abs() <= FRAC_PI_2 {
            1_u32
        } else if sweep.abs() <= PI {
            2
        } else {
            4
        };
        let step = sweep / f64::from(pieces);
        let arm = 4.0 / 3.0 * (step / 4.0).tan();
        let (sin, cos) = step.sin_cos();
        let mut from = self.a - self.center;
        for piece in 1..=pieces {
            let to = if piece == pieces { self.b - self.center } else { Vec2::new(from.x * cos - from.y * sin, from.x * sin + from.y * cos) };
            let (leaves, arrives) = (Vec2::new(-from.y, from.x) * arm, Vec2::new(-to.y, to.x) * arm);
            let end = if piece == pieces { self.b } else { self.center + to };
            out.curve_to(self.center + from + leaves, self.center + to - arrives, end);
            from = to;
        }
    }
}

/// `path` with every corner rounded to `radius` (`Rounding`), as a frame draws it.
#[must_use]
pub fn round(path: &BezPath, radius: f64) -> BezPath {
    if !(radius.is_finite() && radius > 0.0) {
        return path.clone();
    }
    let mut out = BezPath::new();
    let mut run: Vec<PathEl> = Vec::new();
    for el in path.elements() {
        match el {
            PathEl::MoveTo(_) => {
                flush(&mut run, radius, &mut out);
                run.push(*el);
            }
            _ => run.push(*el),
        }
    }
    flush(&mut run, radius, &mut out);
    out
}

/// A subpath: its elements from a `MoveTo` to the next.
fn flush(run: &mut Vec<PathEl>, radius: f64, out: &mut BezPath) {
    if run.is_empty() {
        return;
    }
    if let Some((points, closed)) = lines_of(run) {
        emit_rounded(&points, closed, radius, out);
    } else if let Some(rounded) = Outline::of(run).and_then(|outline| outline.rounded(radius)) {
        out.extend(rounded);
    } else {
        out.extend(run.iter().copied());
    }
    run.clear();
}

/// The vertices of a subpath that is only straight segments, and whether it is closed (a `ClosePath`, or the last point back on the first).
fn lines_of(run: &[PathEl]) -> Option<(Vec<Point>, bool)> {
    let mut points = Vec::with_capacity(run.len());
    let mut closed = false;
    for (i, el) in run.iter().enumerate() {
        match (i, el) {
            (0, PathEl::MoveTo(p)) => points.push(*p),
            (_, PathEl::LineTo(p)) if i > 0 => points.push(*p),
            (_, PathEl::ClosePath) if i + 1 == run.len() => closed = true,
            _ => return None,
        }
    }
    vertices(points, closed)
}

/// The corners a run of straight segments through `points` has: a repeated point is no corner, and a run that ends where it began is
/// closed. `None` when fewer than three remain, which have no corner to round.
pub fn vertices(mut points: Vec<Point>, mut closed: bool) -> Option<(Vec<Point>, bool)> {
    points.dedup_by(|a, b| a.distance(*b) < NO_LENGTH);
    if points.len() > 1 && points.first().zip(points.last()).is_some_and(|(a, b)| a.distance(*b) < NO_LENGTH) {
        points.pop();
        closed = true;
    }
    if points.len() < 3 {
        return None;
    }
    Some((points, closed))
}

/// The rounding of corner `i` of the outline through `points` to `radius`, or `None` where there is no corner to round: a straight run,
/// a fold back on itself, or an edge of no length. The radius is cut down so that the arc takes no more than half of either edge.
pub fn corner(points: &[Point], i: usize, radius: f64) -> Option<Corner> {
    let n = points.len().max(1);
    let (prev, here, next) = (points.get((i + n - 1) % n)?, points.get(i)?, points.get((i + 1) % n)?);
    let (to_prev, to_next) = (*prev - *here, *next - *here);
    let (len_prev, len_next) = (to_prev.hypot(), to_next.hypot());
    if len_prev < NO_LENGTH || len_next < NO_LENGTH {
        return None;
    }
    let (u0, u1) = (to_prev / len_prev, to_next / len_next);
    let cos_theta = (u0.dot(u1)).clamp(-1.0, 1.0);
    let theta = cos_theta.acos();
    // A straight run, or a fold back on itself, has no corner to round.
    if theta < 1.0e-6 || (PI - theta) < 1.0e-6 {
        return None;
    }
    let tangent = radius / (theta / 2.0).tan();
    let d = tangent.min(len_prev / 2.0).min(len_next / 2.0);
    if !(d.is_finite() && d > 0.0) {
        return None;
    }
    let r = d * (theta / 2.0).tan();
    let turn = PI - theta;
    let k = 4.0 / 3.0 * (turn / 4.0).tan() * r;
    let (a, b) = (*here + u0 * d, *here + u1 * d);
    let center = *here + (u0 + u1).normalize() * (r / (theta / 2.0).sin());
    Some(Corner { a, b, center, radius: r, turn, left: u1.cross(u0) > 0.0, controls: Some((a - u0 * k, b - u1 * k)) })
}

fn emit_rounded(points: &[Point], closed: bool, radius: f64, out: &mut BezPath) {
    let n = points.len();
    let mut first = true;
    let range: Vec<usize> = if closed { (0..n).collect() } else { (1..n.saturating_sub(1)).collect() };
    if !closed && let Some(p) = points.first() {
        out.move_to(*p);
        first = false;
    }
    for i in range {
        match corner(points, i, radius) {
            Some(c) => {
                if first {
                    out.move_to(c.a);
                    first = false;
                } else {
                    out.line_to(c.a);
                }
                c.draw(out);
            }
            None => {
                if let Some(p) = points.get(i) {
                    if first {
                        out.move_to(*p);
                        first = false;
                    } else {
                        out.line_to(*p);
                    }
                }
            }
        }
    }
    if !closed {
        if let Some(p) = points.last() {
            out.line_to(*p);
        }
    } else {
        out.close_path();
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/geom/src/corners/tests.rs"]
mod tests;
