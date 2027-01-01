//! The sides of a path with its corners rounded (`Rounding`): a corner is a side of its own, an arc, and the edges between
//! are shortened to meet it. The corners are those of the outline that is filled and stroked, but for one beside a `NURBSTo` or a spline, which stays.
//! The sides run from the end of the corner at the first point: edge, corner, edge, and so on.

use diacraft_geom::DrawStep;
use diacraft_geom::corners::{Corner, Stretch, corner, stretches, vertices};
use kurbo::{CubicBez, Line, ParamCurve as _, PathSeg, Point, QuadBez, Vec2};

use super::side::{Arc, NO_LENGTH, Side, Trace};
use super::steps;

/// How far from a right angle a corner of a box may turn, in radians.
const SQUARE: f64 = 1.0e-6;

/// One path as it is drawn: its sides, and the segments that draw each, with the number of the side.
#[derive(Default)]
pub(super) struct Drawn {
    pub sides: Vec<Side>,
    pieces: Vec<(usize, PathSeg)>,
}

impl Drawn {
    /// Takes the segment that `step` draws from the point `from` as a piece of the last side.
    pub(super) fn piece(&mut self, from: Point, step: &DrawStep) {
        let segment = match *step {
            DrawStep::Jump(_) => return,
            DrawStep::Line(to) => PathSeg::Line(Line::new(from, to)),
            DrawStep::Quad(c, to) => PathSeg::Quad(QuadBez::new(from, c, to)),
            DrawStep::Cubic(a, b, to) => PathSeg::Cubic(CubicBez::new(from, a, b, to)),
        };
        self.pieces.push((self.sides.len().saturating_sub(1), segment));
    }
}

/// The sides of `drawn`, a path that is closed or not, with its corners rounded to `radius`.
pub(super) fn rounded(drawn: Drawn, closed: bool, radius: f64, amount: u8) -> Vec<Side> {
    let Some(points) = points_of(&drawn.sides) else { return beside_curves(drawn, closed, radius, amount) };
    let sides = drawn.sides;
    let Some((points, closed)) = vertices(points, closed) else { return sides };
    let count = points.len();
    let at_corner = |i: usize| (closed || (i > 0 && i + 1 < count)).then(|| corner(&points, i, radius)).flatten();
    let corners: Vec<Option<Corner>> = (0..count).map(at_corner).collect();
    let edges = if closed { count } else { count.saturating_sub(1) };
    let at = |i: usize| points.get(i).copied().unwrap_or(Point::ZERO);
    let arc = |i: usize| corners.get(i).copied().flatten();
    // The ends of the edge that leaves the point `i`: from the corner there to the corner it meets.
    let edge = |i: usize| {
        let next = (i + 1) % count;
        (arc(i).map_or_else(|| at(i), |c| c.b), arc(next).map_or_else(|| at(next), |c| c.a))
    };
    // An edge that its corners leave no length of is no side, and a box that lost a side does not count as a box that is drawn.
    let kept = |(from, to): (Point, Point)| from.distance(to) >= NO_LENGTH;
    let drawn = closed && (0..edges).all(|i| kept(edge(i))) && drawn_box(&points, &corners);
    let mut out = Vec::new();
    // Each edge, then the corner it meets: the corner at the first point of a closed path comes last.
    for i in 0..edges {
        let (from, to) = edge(i);
        if kept((from, to)) {
            out.push(Side { trace: Trace::Line(from, to), steps: steps::of_line(amount) });
        }
        out.extend(arc((i + 1) % count).map(|c| corner_side(&c, amount, drawn)));
    }
    out
}

/// [`rounded`] for a path that has a curve among its sides: what the corners of the outline that is drawn leave of each side, and each corner as a side of its own. The place where an arc meets a curve
/// that is walked by its own parameter is not known there, so a corner beside one stays.
fn beside_curves(drawn: Drawn, closed: bool, radius: f64, amount: u8) -> Vec<Side> {
    let Drawn { sides, pieces } = drawn;
    let by_its_parameter = |side: usize| sides.get(side).is_some_and(|side| matches!(side.trace, Trace::Curve(_)));
    let Some(stretches) = stretches(pieces, closed, radius, by_its_parameter) else { return sides };
    let stretch = |stretch: Stretch| match stretch {
        Stretch::Side { side, from, to } => part(sides.get(side)?, from, to, amount),
        Stretch::Corner(corner) => Some(corner_side(&corner, amount, false)),
    };
    stretches.into_iter().filter_map(stretch).collect()
}

/// What two corners leave of a side: from one share of it to another, where these two points are. `None` for a straight side with no length left.
fn part(side: &Side, (low, from): (f64, Point), (high, to): (f64, Point), amount: u8) -> Option<Side> {
    if low <= 0.0 && high >= 1.0 {
        return Some(side.clone());
    }
    match &side.trace {
        Trace::Line(..) => (from.distance(to) >= NO_LENGTH).then_some(Side { trace: Trace::Line(from, to), steps: side.steps }),
        Trace::Arc(arc) => {
            let (start, end) = (angle_of(arc, from, low), angle_of(arc, to, high));
            let arc = Arc { start, sweep: end - start, ..*arc };
            Some(Side { trace: Trace::Arc(arc), steps: steps::of_arc(amount, &arc) })
        }
        Trace::Bezier(curve) => Some(Side { trace: Trace::Bezier(curve.subsegment(low..high)), steps: side.steps }),
        Trace::Curve(_) => Some(side.clone()),
    }
}

/// The parameter of the arc at the point `at`, which is about this share along it.
fn angle_of(arc: &Arc, at: Point, share: f64) -> f64 {
    let near = arc.start + arc.sweep * share;
    let (from_center, both) = (at - arc.center, arc.u.cross(arc.v));
    let angle = (arc.u.cross(from_center) / both).atan2(from_center.cross(arc.v) / both);
    let angle = angle + std::f64::consts::TAU * ((near - angle) / std::f64::consts::TAU).round();
    if angle.is_finite() { angle } else { near }
}

/// The points a path of straight sides runs through, or `None` when one of its sides is a curve.
fn points_of(sides: &[Side]) -> Option<Vec<Point>> {
    let mut out = Vec::new();
    for side in sides {
        let Trace::Line(from, to) = side.trace else { return None };
        if out.is_empty() {
            out.push(from);
        }
        out.push(to);
    }
    Some(out)
}

/// Whether the path is a box as one is drawn: four right angles, its sides along the axes, from the lower left corner counterclockwise.
fn drawn_box(points: &[Point], corners: &[Option<Corner>]) -> bool {
    let [a, b, c, d] = points else { return false };
    let square = corners.iter().all(|c| c.is_some_and(|c| (c.turn - std::f64::consts::FRAC_PI_2).abs() < SQUARE));
    let along = (a.y - b.y).abs() < SQUARE && (a.x - d.x).abs() < SQUARE && (c.x - b.x).abs() < SQUARE;
    square && along && b.x > a.x && d.y > a.y
}

/// The side of one rounded corner, which has the steps of an arc of its turn.
fn corner_side(corner: &Corner, amount: u8, drawn: bool) -> Side {
    let (u, v) = (Vec2::new(corner.radius, 0.0), Vec2::new(0.0, corner.radius));
    let arc = Arc { center: corner.center, u, v, start: (corner.a - corner.center).atan2(), sweep: corner.sweep() };
    let steps = steps::of_corner(amount, &arc, drawn);
    Side { trace: Trace::Arc(arc), steps }
}
