//! A convex shape with a line round its own outline: the two together are what lies inside the line's outer edge, so their union needs no search for where the paths cross. Boxes, rounded
//! boxes, ellipses and diamonds are drawn so, which are most of the shapes of a page.

use std::f64::consts::TAU;

use kurbo::{BezPath, PathEl, Point, Shape as _, Stroke, StrokeOpts, Vec2};

/// Two points closer than this, in paper inches, are one: a side between them has no direction.
const NO_LENGTH: f64 = 1.0e-9;

/// A turn smaller than this, in radians, is none: a circle's arcs meet on a straight tangent, to within what a number holds.
const NO_TURN: f64 = 1.0e-6;

/// What the shape filled in `fill` and the line stroked along `line` with `pen` cover together, as one ring true to `tolerance`. `None` when the line is dashed or does not run all round
/// the fill's own outline, or when that outline is not convex.
pub(crate) fn with_its_line(fill: &BezPath, line: &BezPath, pen: &Stroke, tolerance: f64) -> Option<BezPath> {
    if !pen.dash_pattern.is_empty() || !(pen.width > 0.0 && pen.width.is_finite()) || fill.elements() != line.elements() || !is_convex(fill) {
        return None;
    }
    // The stroke of a closed ring is two rings, one on each side of it. The larger is outside the shape, and the shape covers all inside it.
    let sides = kurbo::stroke(line.iter(), pen, &StrokeOpts::default(), tolerance);
    let rings = sides.elements().chunk_by(|_, next| !matches!(next, PathEl::MoveTo(_))).map(|ring| BezPath::from_vec(ring.to_vec()));
    rings.max_by(|a, b| a.area().abs().total_cmp(&b.area().abs()))
}

/// Whether `path` is one closed ring that turns one way, once round. The points that shape its curves are taken as its corners: where they are those of a convex polygon, so is the ring.
fn is_convex(path: &BezPath) -> bool {
    let Some((PathEl::ClosePath, ring)) = path.elements().split_last().filter(|_| path.is_finite()) else { return false };
    let mut points: Vec<Point> = Vec::with_capacity(ring.len());
    for (i, el) in ring.iter().enumerate() {
        match *el {
            PathEl::MoveTo(p) if i == 0 => points.push(p),
            PathEl::LineTo(p) => points.push(p),
            PathEl::QuadTo(a, p) => points.extend([a, p]),
            PathEl::CurveTo(a, b, p) => points.extend([a, b, p]),
            PathEl::MoveTo(_) | PathEl::ClosePath => return false,
        }
    }
    let ends = points.iter().skip(1).chain(points.first());
    let sides: Vec<Vec2> = points.iter().zip(ends).map(|(a, b)| *b - *a).filter(|side| side.hypot() > NO_LENGTH).collect();
    let nexts = sides.iter().skip(1).chain(sides.first());
    let turns = || sides.iter().zip(nexts.clone()).map(|(a, b)| a.cross(*b).atan2(a.dot(*b)));
    let one_way = turns().all(|turn| turn > -NO_TURN) || turns().all(|turn| turn < NO_TURN);
    one_way && (turns().sum::<f64>().abs() - TAU).abs() < 1.0e-3
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/effects/convex/tests.rs"]
mod tests;
