//! A path of the outline module as the polygon an end is moved to: its curves as straight steps.

use super::{Outline, placed};
use crate::model::figures::outlines::Seg;
use crate::read::geom::Pt;

/// The steps an arc or a curve of an outline is flattened to.
const ARC_STEPS: u32 = 16;

/// The corners of a path of the outline module, in px: its lines as they are, each arc flattened to [`ARC_STEPS`] points of the half ellipse that joins its two ends through `via`,
/// and each cubic curve to [`ARC_STEPS`] of its points. A point of lengths is where it is in the box, and a corner's arc the two lines through its middle.
pub(super) fn polygon(segs: &[Seg], w: f64, h: f64) -> Outline {
    let mut points: Vec<Pt> = Vec::with_capacity(segs.len().saturating_add(2 * ARC_STEPS as usize));
    let mut pen = (0.0f64, 0.0f64);
    for seg in segs {
        match *seg {
            Seg::Move(x, y) | Seg::Line(x, y) => {
                points.push(Pt { x: x * w, y: y * h });
                pen = (x, y);
            }
            Seg::Arc { to, via, .. } => {
                // A half ellipse: its ends are opposite ends of one axis, and `via` is the end of the other half-axis.
                let c = ((pen.0 + to.0) * 0.5, (pen.1 + to.1) * 0.5);
                let a = (pen.0 - c.0, pen.1 - c.1);
                let b = (via.0 - c.0, via.1 - c.1);
                for i in 1..=ARC_STEPS {
                    let t = std::f64::consts::PI * f64::from(i) / f64::from(ARC_STEPS);
                    let (sin, cos) = t.sin_cos();
                    points.push(Pt { x: (c.0 + a.0 * cos + b.0 * sin) * w, y: (c.1 + a.1 * cos + b.1 * sin) * h });
                }
                pen = to;
            }
            Seg::Cubic { c1, c2, to } => {
                for i in 1..=ARC_STEPS {
                    let p = cubic_at(pen, c1, c2, to, f64::from(i) / f64::from(ARC_STEPS));
                    points.push(Pt { x: p.0 * w, y: p.1 * h });
                }
                pen = to;
            }
            Seg::MoveAt(ref p) | Seg::LineAt(ref p) => points.push(placed(p, w, h)),
            Seg::CornerAt { ref via, ref to } | Seg::ArcAt { ref via, ref to, .. } => points.extend([placed(via, w, h), placed(to, w, h)]),
            // No path of these is the outline that ends a connector: the end of each is enough.
            Seg::QuadAt { ref to, .. } | Seg::CubicAt { ref to, .. } => points.push(placed(to, w, h)),
            Seg::Ellipse(_) | Seg::EllipseAt { .. } => {}
        }
    }
    if points.len() < 3 { Outline::Rect } else { Outline::Poly(points) }
}

/// The point of a cubic curve at `t`, from `p0` pulled by `c1` and `c2` to `p3`.
fn cubic_at(p0: (f64, f64), c1: (f64, f64), c2: (f64, f64), p3: (f64, f64), t: f64) -> (f64, f64) {
    let s = 1.0 - t;
    let (a, b, c, d) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
    (a * p0.0 + b * c1.0 + c * c2.0 + d * p3.0, a * p0.1 + b * c1.1 + c * c2.1 + d * p3.1)
}
