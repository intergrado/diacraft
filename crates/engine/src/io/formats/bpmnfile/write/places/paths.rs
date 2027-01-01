//! The corners of an edge on the plane: the path of a connector as it is drawn, from its begin to its end, with each curve as short straight pieces.

use diacraft_doc::{ShapeRef, SheetRef};
use diacraft_geom::kurbo::{PathEl, Point};

use super::units::{Units, finite};
use crate::draw::{Reader, path_on_page};

/// The most straight pieces that the curves of one edge go out as.
const MOST_PIECES: usize = 64;

/// How far, in units of the diagram, a straight piece may leave its curve.
const TOLERANCE: f64 = 1.0;

/// How near two points of an edge are the same.
const SAME: f64 = 1e-6;

/// The corners of an edge and whether a curve was cut into straight pieces.
#[derive(Debug, Default)]
pub(super) struct Route {
    pub points: Vec<(f64, f64)>,
    pub curved: bool,
}

/// The corners of the connector at `at` on the plane, a point equal to the one before dropped while two remain. Fewer than two for a connector that draws no path.
pub(super) fn of_connector(reader: &Reader<'_>, units: &Units, at: &ShapeRef) -> Route {
    let steps = path_on_page(reader, at).into_iter().map(|step| on_plane(units, step)).collect::<Vec<_>>();
    let mut route = straight(&steps);
    apart(&mut route.points);
    route
}

/// The points of the begin and the end cells of the connector at `at`, on the plane.
pub(super) fn ends(reader: &Reader<'_>, units: &Units, at: &ShapeRef) -> [(f64, f64); 2] {
    let sheet = SheetRef::Shape(at.clone());
    [("BeginX", "BeginY"), ("EndX", "EndY")].map(|(x, y)| {
        let p = reader.parent_to_page(at, (finite(reader.number(&sheet, x)), finite(reader.number(&sheet, y))));
        plain(units.point(p))
    })
}

/// A point with no number that is none.
pub(super) fn plain((x, y): (f64, f64)) -> (f64, f64) {
    (finite(x), finite(y))
}

/// The step in units of the diagram: the map is affine, so that a curve's control points map with it.
fn on_plane(units: &Units, step: PathEl) -> PathEl {
    let at = |p: Point| {
        let (x, y) = plain(units.point((p.x, p.y)));
        Point::new(x, y)
    };
    match step {
        PathEl::MoveTo(p) => PathEl::MoveTo(at(p)),
        PathEl::LineTo(p) => PathEl::LineTo(at(p)),
        PathEl::QuadTo(a, p) => PathEl::QuadTo(at(a), at(p)),
        PathEl::CurveTo(a, b, p) => PathEl::CurveTo(at(a), at(b), at(p)),
        PathEl::ClosePath => PathEl::ClosePath,
    }
}

/// The corners of the steps, each curve cut into equal shares of its parameter.
fn straight(steps: &[PathEl]) -> Route {
    let mut counts = pieces_wanted(steps);
    let curved = !counts.is_empty();
    share_out(&mut counts);
    let mut counts = counts.into_iter();
    let mut pen = Point::ORIGIN;
    let mut points = Vec::new();
    for step in steps {
        match *step {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => points.push((p.x, p.y)),
            PathEl::QuadTo(a, p) => cut(&mut points, counts.next(), |t| quad(pen, a, p, t)),
            PathEl::CurveTo(a, b, p) => cut(&mut points, counts.next(), |t| cubic(pen, a, b, p, t)),
            PathEl::ClosePath => {}
        }
        pen = step.end_point().unwrap_or(pen);
    }
    Route { points, curved }
}

/// The straight pieces that each curve of the steps needs to stay within the tolerance (Wang's bound).
fn pieces_wanted(steps: &[PathEl]) -> Vec<usize> {
    let bend = |a: Point, b: Point, c: Point| (a.x - 2.0 * b.x + c.x).hypot(a.y - 2.0 * b.y + c.y);
    let mut pen = Point::ORIGIN;
    let mut wanted = Vec::new();
    for step in steps {
        match *step {
            PathEl::QuadTo(a, p) => wanted.push(whole((bend(pen, a, p) / (4.0 * TOLERANCE)).sqrt())),
            PathEl::CurveTo(a, b, p) => wanted.push(whole((0.75 * bend(pen, a, b).max(bend(a, b, p)) / TOLERANCE).sqrt())),
            _ => {}
        }
        pen = step.end_point().unwrap_or(pen);
    }
    wanted
}

/// `n` rounded up, from 1 to 1,000,000.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is held from 1 to 1,000,000")]
fn whole(n: f64) -> usize {
    finite(n).ceil().clamp(1.0, 1_000_000.0) as usize
}

/// Holds the pieces of all the curves to [`MOST_PIECES`], in the shares they wanted, each curve at least one.
fn share_out(counts: &mut [usize]) {
    let total = counts.iter().fold(0_usize, |sum, n| sum.saturating_add(*n));
    if total <= MOST_PIECES {
        return;
    }
    for count in counts.iter_mut() {
        *count = (count.saturating_mul(MOST_PIECES) / total).max(1);
    }
    let mut held = counts.iter().sum::<usize>();
    for count in counts.iter_mut() {
        if held >= MOST_PIECES {
            break;
        }
        *count = count.saturating_add(1);
        held = held.saturating_add(1);
    }
}

/// The points of a curve after its begin, at equal shares of its parameter.
#[expect(clippy::cast_precision_loss, reason = "the count is at most MOST_PIECES or the number of curves")]
fn cut(points: &mut Vec<(f64, f64)>, count: Option<usize>, at: impl Fn(f64) -> Point) {
    let count = count.unwrap_or(1).max(1);
    for k in 1..=count {
        let p = at(k as f64 / count as f64);
        points.push((p.x, p.y));
    }
}

fn quad(p0: Point, p1: Point, p2: Point, t: f64) -> Point {
    let s = 1.0 - t;
    Point::new(s * s * p0.x + 2.0 * s * t * p1.x + t * t * p2.x, s * s * p0.y + 2.0 * s * t * p1.y + t * t * p2.y)
}

fn cubic(p0: Point, p1: Point, p2: Point, p3: Point, t: f64) -> Point {
    let s = 1.0 - t;
    let (a, b, c, d) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
    Point::new(a * p0.x + b * p1.x + c * p2.x + d * p3.x, a * p0.y + b * p1.y + c * p2.y + d * p3.y)
}

/// Drops each point equal to the one before it while two remain.
pub(super) fn apart(points: &mut Vec<(f64, f64)>) {
    let mut left = points.len();
    let mut kept: Vec<(f64, f64)> = Vec::with_capacity(points.len());
    for &p in points.iter() {
        let same = kept.last().is_some_and(|q| (q.0 - p.0).abs() <= SAME && (q.1 - p.1).abs() <= SAME);
        if same && left > 2 {
            left -= 1;
        } else {
            kept.push(p);
        }
    }
    *points = kept;
}
