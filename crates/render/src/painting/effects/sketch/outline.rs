//! The paths of a `Geometry` section as their sides (Sides): each row is a side, so is each straight
//! piece of a `PolylineTo`, a `NURBSTo` or a spline is one, a whole ellipse is one, and a corner that `Rounding` makes is one (`rounding.rs`).

use diacraft_geom::{Bound, DrawStep, GeomRow, NurbsCurve, RowDraw, build_row_draws, circular_arc, elliptical_arc, is_closed};
use kurbo::{CubicBez, Point, QuadBez, Size, Vec2};

use super::rounding::{Drawn, rounded};
use super::side::{Arc, NO_LENGTH, Side, Trace};
use super::steps;

/// One path of a section: its sides in order.
#[derive(Clone, Debug)]
pub(super) struct Run {
    pub sides: Vec<Side>,
    /// Whether it ends where it began: its ends then take no line ends.
    pub closed: bool,
}

/// The rows being read: where the pen is and the path it draws.
struct Walk<'a> {
    rows: &'a [GeomRow],
    size: Size,
    amount: u8,
    pen: Option<Point>,
    run: Drawn,
    runs: Vec<Drawn>,
}

impl Walk<'_> {
    fn end_run(&mut self) {
        if !self.run.sides.is_empty() {
            self.runs.push(std::mem::take(&mut self.run));
        }
    }

    /// The sides of what one row, or one run of spline rows, drew.
    fn row(&mut self, drawn: &RowDraw) {
        let Some(row) = self.rows.get(drawn.first) else { return };
        // A spline row is one curve whatever draws it: one of degree 1 is drawn with straight pieces.
        let spline = matches!(row, GeomRow::NurbsTo { .. } | GeomRow::SplineStart { .. });
        let curved = drawn.steps.iter().any(|s| matches!(s, DrawStep::Cubic(..) | DrawStep::Quad(..)) || (spline && matches!(s, DrawStep::Line(_))));
        let traced = if curved { self.trace(row, drawn) } else { None };
        match traced {
            Some((trace, count)) => self.whole(trace, count, &drawn.steps),
            None => drawn.steps.iter().for_each(|step| self.step(step)),
        }
    }

    /// The one side that a row makes when it is one curve, with its steps.
    fn trace(&self, row: &GeomRow, drawn: &RowDraw) -> Option<(Trace, usize)> {
        let pen = self.pen;
        match row {
            GeomRow::ArcTo { x, y, bow } => {
                let arc = circular_arc(pen?, Point::new(*x, *y), *bow, self.size).ok()?;
                let (u, v) = (Vec2::new(arc.radius, 0.0), Vec2::new(0.0, arc.radius));
                Some(self.arc(Arc { center: arc.center, u, v, start: arc.start_angle, sweep: arc.sweep }))
            }
            GeomRow::EllipticalArcTo { x, y, mid_x, mid_y, angle, ratio } => {
                self.elliptical((pen?, Point::new(*mid_x, *mid_y), Point::new(*x, *y)), (*angle, *ratio))
            }
            GeomRow::RelEllipticalArcTo { x, y, mid_x, mid_y, angle, ratio } => {
                let scaled = |x: f64, y: f64| Point::new(x * self.size.width, y * self.size.height);
                self.elliptical((pen?, scaled(*mid_x, *mid_y), scaled(*x, *y)), (*angle, *ratio))
            }
            GeomRow::Ellipse { x, y, first_x, first_y, second_x, second_y } => {
                let center = Point::new(*x, *y);
                let (u, v) = (Point::new(*first_x, *first_y) - center, Point::new(*second_x, *second_y) - center);
                let arc = Arc { center, u, v, start: 0.0, sweep: std::f64::consts::TAU };
                Some((Trace::Arc(arc), steps::of_ellipse(self.amount)))
            }
            GeomRow::NurbsTo { .. } => Some(self.nurbs(NurbsCurve::from_nurbs_to(pen?, self.size, row).ok()?)),
            GeomRow::SplineStart { .. } => {
                let run = self.rows.get(drawn.first..drawn.first.saturating_add(drawn.rows))?;
                let curve = NurbsCurve::from_spline(pen?, run).ok()?;
                let count = steps::of_spline(self.amount, curve.points().len());
                Some((Trace::Curve(Box::new(curve)), count))
            }
            _ => None,
        }
    }

    fn arc(&self, arc: Arc) -> (Trace, usize) {
        (Trace::Arc(arc), steps::of_arc(self.amount, &arc))
    }

    fn elliptical(&self, (pen, mid, end): (Point, Point, Point), (angle, ratio): (f64, f64)) -> Option<(Trace, usize)> {
        let arc = elliptical_arc(pen, mid, end, angle, ratio).ok()?;
        let (sin, cos) = arc.rotation.sin_cos();
        let (u, v) = (Vec2::new(cos, sin) * arc.radii.x, Vec2::new(-sin, cos) * arc.radii.y);
        Some(self.arc(Arc { center: arc.center, u, v, start: arc.start_angle, sweep: arc.sweep }))
    }

    /// A `NURBSTo`: its spans are the stretches between two knots that differ.
    fn nurbs(&self, curve: NurbsCurve) -> (Trace, usize) {
        let knots = curve.knots();
        let spans = (curve.degree()..curve.points().len()).filter(|&s| knots.get(s) < knots.get(s.saturating_add(1))).count();
        let count = steps::of_nurbs(self.amount, curve.degree(), spans);
        (Trace::Curve(Box::new(curve)), count)
    }

    /// A row that is one side: the jumps before and after what it draws, and the side between them.
    fn whole(&mut self, trace: Trace, count: usize, drawn: &[DrawStep]) {
        let jumps = |s: &&DrawStep| matches!(s, DrawStep::Jump(_));
        let before = drawn.iter().take_while(jumps).count();
        let after = drawn.iter().rev().take_while(jumps).count().min(drawn.len().saturating_sub(before));
        let body = drawn.len().saturating_sub(after);
        drawn.iter().take(before).for_each(|s| self.step(s));
        self.run.sides.push(Side { trace, steps: count });
        for step in drawn.get(before..body).unwrap_or_default() {
            if let Some(from) = self.pen.replace(end_of(step)) {
                self.run.piece(from, step);
            }
        }
        drawn.iter().skip(body).for_each(|s| self.step(s));
    }

    /// A step drawn as it is: a jump ends the path, a segment is a side of its own.
    fn step(&mut self, step: &DrawStep) {
        let to = end_of(step);
        let Some(from) = self.pen.replace(to) else {
            self.end_run();
            return;
        };
        let (trace, count) = match *step {
            DrawStep::Jump(_) => {
                self.end_run();
                return;
            }
            // Measured for the edge that rounded corners leave nothing of. A row that ends where it began is taken the same, unmeasured.
            DrawStep::Line(_) if from.distance(to) < NO_LENGTH => return,
            DrawStep::Line(_) => (Trace::Line(from, to), steps::of_line(self.amount)),
            DrawStep::Quad(c, _) => (Trace::Bezier(QuadBez::new(from, c, to).raise()), steps::of_nurbs(self.amount, 2, 1)),
            DrawStep::Cubic(a, b, _) => (Trace::Bezier(CubicBez::new(from, a, b, to)), steps::of_nurbs(self.amount, 3, 1)),
        };
        self.run.sides.push(Side { trace, steps: count });
        self.run.piece(from, step);
    }
}

/// The paths of a section of `rows`, for a shape of `size`, its corners rounded to `rounding`. Rows that draw nothing, and a section that
/// cannot be drawn, give no sides.
pub(super) fn runs(rows: &[GeomRow], size: Size, rounding: f64, amount: u8) -> Vec<Run> {
    let Ok(drawn) = build_row_draws(rows, size, Bound::default()) else { return Vec::new() };
    let mut walk = Walk { rows, size, amount, pen: None, run: Drawn::default(), runs: Vec::new() };
    for row in &drawn.rows {
        walk.row(row);
    }
    walk.end_run();
    walk.runs.into_iter().map(|drawn| run(drawn, rounding, amount)).collect()
}

fn run(drawn: Drawn, rounding: f64, amount: u8) -> Run {
    let closed = drawn.sides.first().zip(drawn.sides.last()).is_some_and(|(a, b)| is_closed(a.point(0), b.point(b.steps)));
    let sides = if rounding > 0.0 && rounding.is_finite() { rounded(drawn, closed, rounding, amount) } else { drawn.sides };
    Run { sides, closed }
}

/// Where the pen is after a step.
fn end_of(step: &DrawStep) -> Point {
    match *step {
        DrawStep::Jump(p) | DrawStep::Line(p) | DrawStep::Quad(_, p) | DrawStep::Cubic(_, _, p) => p,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/sketch/outline/tests.rs"]
mod tests;
