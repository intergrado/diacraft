//! A side of an outline with its circle found.

use kurbo::{Arc, BezPath, Point, Vec2};

/// The most the cubic curves of an arc leave the circle, in `S`.
const TOLERANCE: f64 = 1.0e-5;

/// A side of an outline with its circle found: a straight side, or an arc of a circle that runs from the angle `start` through `sweep` radians
/// (positive from the x axis toward the y axis).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineEndCurve {
    /// A straight side.
    Line { from: Point, to: Point },
    /// An arc.
    Arc { centre: Point, radius: f64, start: f64, sweep: f64 },
}

impl LineEndCurve {
    /// The point at share `t` of the way along the side.
    pub fn point(&self, t: f64) -> Point {
        match *self {
            LineEndCurve::Line { from, to } => from.lerp(to, t),
            LineEndCurve::Arc { centre, radius, start, sweep } => centre + Vec2::from_angle(start + sweep * t) * radius,
        }
    }

    /// The side moved `offset` to the left of its way (to the side the y axis is of the x axis): a straight side beside itself, an arc with the
    /// same centre and a radius that is `offset` less or more.
    pub fn parallel(&self, offset: f64) -> LineEndCurve {
        match *self {
            LineEndCurve::Line { from, to } => {
                let way = to - from;
                let length = way.hypot();
                let left = if length > 0.0 { Vec2::new(-way.y, way.x) / length } else { Vec2::ZERO };
                LineEndCurve::Line { from: from + left * offset, to: to + left * offset }
            }
            // Left of an arc that turns from x toward y is toward its centre.
            LineEndCurve::Arc { centre, radius, start, sweep } => {
                LineEndCurve::Arc { centre, radius: radius - offset * sweep.signum(), start, sweep }
            }
        }
    }

    /// Draws the side on `path`, whose pen is at its start.
    pub fn append_to(&self, path: &mut BezPath) {
        match *self {
            LineEndCurve::Line { to, .. } => path.line_to(to),
            LineEndCurve::Arc { centre, radius, start, sweep } => {
                for element in Arc::new(centre, (radius, radius), start, sweep, 0.0).append_iter(TOLERANCE) {
                    path.push(element);
                }
            }
        }
    }
}
