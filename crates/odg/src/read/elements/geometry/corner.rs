//! The box of what a path or a list of points draws or moves to, which stands at the corner of its shape, wherever it lies in the view box.

use std::f64::consts::{PI, TAU};

use kurbo::{CubicBez, ParamCurveExtrema, QuadBez};

use super::{Row, Section, ViewBox};

/// The part of an ellipse an arc draws: its centre, its radii, the turn of its axes, and the angle of the ellipse's parameter it begins at and the angle it goes over, in radians.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sweep {
    pub centre: (f64, f64),
    pub radii: (f64, f64),
    pub turn: f64,
    pub from: f64,
    pub over: f64,
}

/// The least x and the least y of what is drawn, in view-box units: the upper left corner of its box.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Corner {
    x: f64,
    y: f64,
}

impl Corner {
    /// The corner of nothing yet.
    pub(crate) const NOTHING: Corner = Corner { x: f64::INFINITY, y: f64::INFINITY };

    /// Takes a point into the box.
    pub(crate) fn point(&mut self, (x, y): (f64, f64)) {
        self.x = self.x.min(x);
        self.y = self.y.min(y);
    }

    /// Takes a cubic curve into the box: its own extremes, not its control points.
    pub(crate) fn cubic(&mut self, [from, first, second, to]: [(f64, f64); 4]) {
        self.curve(&CubicBez::new(from, first, second, to));
    }

    /// Takes a quadratic curve into the box, as [`Corner::cubic`] a cubic one.
    pub(crate) fn quadratic(&mut self, [from, control, to]: [(f64, f64); 3]) {
        self.curve(&QuadBez::new(from, control, to));
    }

    fn curve(&mut self, curve: &impl ParamCurveExtrema) {
        let around = curve.bounding_box();
        self.point((around.x0, around.y0));
    }

    /// Takes an arc of an ellipse into the box: the points of its sweep where x or y turns back. Its two ends are points of the path and are taken as such.
    pub(super) fn arc(&mut self, sweep: &Sweep) {
        let (sin, cos) = sweep.turn.sin_cos();
        let (rx, ry) = sweep.radii;
        for turning in [(-ry * sin).atan2(rx * cos), (ry * cos).atan2(rx * sin)] {
            for at in [turning, turning + PI] {
                let along = if sweep.over >= 0.0 { at - sweep.from } else { sweep.from - at };
                if along.rem_euclid(TAU) <= sweep.over.abs() {
                    let (ex, ey) = (rx * at.cos(), ry * at.sin());
                    self.point((cos * ex - sin * ey + sweep.centre.0, sin * ex + cos * ey + sweep.centre.1));
                }
            }
        }
    }

    /// Whether this corner is the origin within `tolerance`, or nothing was drawn.
    pub(crate) fn is_at_origin(self, tolerance: f64) -> bool {
        !(self.x.is_finite() && self.y.is_finite()) || (self.x.abs() <= tolerance && self.y.abs() <= tolerance)
    }

    /// Moves the rows of `sections`, shares read from the origin of `vb`, so that this corner is at the corner of the shape.
    pub(super) fn to_the_corner_of_the_shape(self, sections: &mut [Section], vb: &ViewBox) {
        let by = ((vb.left - self.x) / vb.width, (self.y - vb.top) / vb.height);
        if !(by.0.is_finite() && by.1.is_finite()) || by == (0.0, 0.0) {
            return;
        }
        for row in sections.iter_mut().flat_map(|section| &mut section.rows) {
            *row = moved(*row, by);
        }
    }
}

/// `row` with its points `dx` further right and `dy` further up, in shares of the frame. The axes of an arc are the ellipse's and stay.
fn moved(row: Row, (dx, dy): (f64, f64)) -> Row {
    match row {
        Row::RelMoveTo(x, y) => Row::RelMoveTo(x + dx, y + dy),
        Row::RelLineTo(x, y) => Row::RelLineTo(x + dx, y + dy),
        Row::RelCubBezTo { x, y, a, b, c, d } => Row::RelCubBezTo { x: x + dx, y: y + dy, a: a + dx, b: b + dy, c: c + dx, d: d + dy },
        Row::RelQuadBezTo { x, y, a, b } => Row::RelQuadBezTo { x: x + dx, y: y + dy, a: a + dx, b: b + dy },
        Row::RelEllipticalArcTo { x, y, a, b, axes } => Row::RelEllipticalArcTo { x: x + dx, y: y + dy, a: a + dx, b: b + dy, axes },
    }
}
