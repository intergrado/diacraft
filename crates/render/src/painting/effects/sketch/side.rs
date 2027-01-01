//! One side of a hand-drawn outline: a part of the true path, and the equal steps it is cut into.

use diacraft_geom::NurbsCurve;
use kurbo::{CubicBez, ParamCurve, Point, Vec2};

/// A straight piece shorter than this, in inches, is no side: it gets no points, and no numbers go by for it.
pub(super) const NO_LENGTH: f64 = 1.0e-9;

/// An arc of a circle or an ellipse: the point at the parameter `t` is `center + u cos t + v sin t`, from `start` by `sweep` radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Arc {
    pub center: Point,
    pub u: Vec2,
    pub v: Vec2,
    pub start: f64,
    pub sweep: f64,
}

/// The true path of a side.
#[derive(Clone, Debug)]
pub(super) enum Trace {
    /// A straight side, cut at equal lengths.
    Line(Point, Point),
    /// An arc, cut at equal angles of its own parameter.
    Arc(Arc),
    /// A `NURBSTo` or a spline, cut at equal steps of its parameter.
    Curve(Box<NurbsCurve>),
    /// A `RelCubBezTo` or `RelQuadBezTo`, cut at equal steps of its parameter.
    Bezier(CubicBez),
}

/// A side of a path.
#[derive(Clone, Debug)]
pub(super) struct Side {
    pub trace: Trace,
    /// How many equal steps it is cut into: at least 3.
    pub steps: usize,
}

impl Side {
    /// The true point after `i` of the side's steps: its start at 0, its end at [`Side::steps`].
    pub(super) fn point(&self, i: usize) -> Point {
        let share = i as f64 / self.steps.max(1) as f64;
        match &self.trace {
            Trace::Line(from, to) => from.lerp(*to, share),
            Trace::Arc(arc) => {
                let (sin, cos) = (arc.start + arc.sweep * share).sin_cos();
                arc.center + arc.u * cos + arc.v * sin
            }
            Trace::Curve(curve) => {
                let (low, high) = curve.domain();
                curve.eval(low + (high - low) * share)
            }
            Trace::Bezier(curve) => curve.eval(share),
        }
    }
}
