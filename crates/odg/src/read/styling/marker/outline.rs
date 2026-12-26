//! A marker's path (`svg:d`) as closed polygons, its curves flattened. The path is the reader's own ([`geometry::path`]), so a path that does not
//! read here does not read as a shape either.

use std::f64::consts::{PI, TAU};

use crate::read::elements::geometry::{self, ArcAxes, Budget, Row, Section, ViewBox};

/// The longest path read: a marker is a few dozen commands, and a longer one is the stand-in.
const MOST_BYTES: usize = 16 * 1024;

/// The most commands of a path read: with [`ARC_STEPS`], the points of one outline are bounded too.
const MOST_COMMANDS: usize = 512;

/// The straight pieces a curve is cut into.
const CURVE_STEPS: u32 = 8;

/// The straight pieces one arc row (at most half a turn) is cut into.
const ARC_STEPS: u32 = 16;

/// A point of an outline, in the path's own units, `y` running down as in the file.
pub(super) type Point = (f64, f64);

/// The subpaths of `d` as polygons, each closed from its last point to its first; `None` for a path that does not read, that is past the limits
/// or that holds a number that is not finite.
pub(super) fn subpaths(d: &str) -> Option<Vec<Vec<Point>>> {
    if d.len() > MOST_BYTES {
        return None;
    }
    // Shares of a box of one by one are the path's own numbers with `y` turned up.
    let unit = ViewBox { left: 0.0, top: 0.0, width: 1.0, height: 1.0 };
    let mut budget = Budget::new(MOST_COMMANDS);
    let sections = geometry::path(d, &unit, (1.0, 1.0), &mut budget).ok()?.ok()?;
    sections.iter().map(polygon).collect()
}

/// The points of one subpath. The rows are in shares with `y` up, turned back on the way out.
fn polygon(section: &Section) -> Option<Vec<Point>> {
    let mut out: Vec<Point> = Vec::new();
    let mut pen = (0.0, 0.0);
    for row in &section.rows {
        match *row {
            Row::RelMoveTo(x, y) | Row::RelLineTo(x, y) => {
                out.push((x, y));
                pen = (x, y);
            }
            Row::RelQuadBezTo { x, y, a, b } => {
                for step in 1..=CURVE_STEPS {
                    let t = f64::from(step) / f64::from(CURVE_STEPS);
                    let u = 1.0 - t;
                    let at = |p0: f64, p1: f64, p2: f64| u * u * p0 + 2.0 * u * t * p1 + t * t * p2;
                    out.push((at(pen.0, a, x), at(pen.1, b, y)));
                }
                pen = (x, y);
            }
            Row::RelCubBezTo { x, y, a, b, c, d } => {
                for step in 1..=CURVE_STEPS {
                    let t = f64::from(step) / f64::from(CURVE_STEPS);
                    let u = 1.0 - t;
                    let at = |p0: f64, p1: f64, p2: f64, p3: f64| u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3;
                    out.push((at(pen.0, a, c, x), at(pen.1, b, d, y)));
                }
                pen = (x, y);
            }
            Row::RelEllipticalArcTo { x, y, a, b, axes } => {
                arc(&mut out, pen, (a, b), (x, y), axes);
                pen = (x, y);
            }
        }
    }
    let turned: Vec<Point> = out.into_iter().map(|(x, y)| (x, 1.0 - y)).collect();
    turned.iter().all(|(x, y)| x.is_finite() && y.is_finite()).then_some(turned)
}

/// The points of an arc from `from` through `through` to `to`: the ellipse of the row's axes is turned and stretched into a circle, the circle
/// through the three points is walked, and each point is taken back. An arc with no circle (the three in line) is two straight pieces.
fn arc(out: &mut Vec<Point>, from: Point, through: Point, to: Point, axes: ArcAxes) {
    let (angle, ratio) = match axes {
        ArcAxes::Upright { k } => (0.0, k),
        ArcAxes::Turned { c0, d0 } => (c0, d0),
        ArcAxes::Values { d } => (0.0, d),
    };
    let (sin, cos) = angle.sin_cos();
    let round = |p: Point| (cos * p.0 + sin * p.1, (cos * p.1 - sin * p.0) * ratio);
    let back = |p: Point| {
        let y = p.1 / ratio;
        (cos * p.0 - sin * y, sin * p.0 + cos * y)
    };
    let (a, m, b) = (round(from), round(through), round(to));
    let Some((centre, radius)) = circle(a, m, b) else {
        out.extend([through, to]);
        return;
    };
    let turn = |p: Point| (p.1 - centre.1).atan2(p.0 - centre.0);
    let (start, mid, end) = (turn(a), turn(m), turn(b));
    let ahead = |to: f64| (to - start).rem_euclid(TAU);
    // Counter-clockwise when the middle point is met before the end that way round, else the other way.
    let sweep = if ahead(mid) <= ahead(end) { ahead(end) } else { ahead(end) - TAU };
    let sweep = if sweep.abs() < 1e-9 { PI * 2.0 } else { sweep };
    for step in 1..=ARC_STEPS {
        let t = start + sweep * f64::from(step) / f64::from(ARC_STEPS);
        out.push(if step == ARC_STEPS { to } else { back((centre.0 + radius * t.cos(), centre.1 + radius * t.sin())) });
    }
}

/// The circle through three points, or `None` when they are in line or the numbers are not finite.
fn circle(a: Point, b: Point, c: Point) -> Option<(Point, f64)> {
    let twice = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    let square = |p: Point| p.0 * p.0 + p.1 * p.1;
    let x = (square(a) * (b.1 - c.1) + square(b) * (c.1 - a.1) + square(c) * (a.1 - b.1)) / twice;
    let y = (square(a) * (c.0 - b.0) + square(b) * (a.0 - c.0) + square(c) * (b.0 - a.0)) / twice;
    let radius = (a.0 - x).hypot(a.1 - y);
    (twice != 0.0 && x.is_finite() && y.is_finite() && radius.is_finite() && radius > 0.0).then_some(((x, y), radius))
}
