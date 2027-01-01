//! An outline of straight sides and arcs.

use kurbo::{BezPath, PathEl, Point};

use super::{LineEndCurve, LineEndSide};
use crate::arc::elliptical_arc;

/// An outline of straight sides and arcs, from `start` on. A closed one has its last side end at `start`.
#[derive(Clone, Debug, PartialEq)]
pub struct LineEndOutline {
    /// The point the first side starts at.
    pub start: Point,
    /// The sides, each from the end of the one before.
    pub sides: Vec<LineEndSide>,
    /// Whether the outline is a closed form; an open one is a stroke.
    pub closed: bool,
}

impl LineEndOutline {
    /// The sides with their circles found.
    pub fn curves(&self) -> Vec<LineEndCurve> {
        let mut from = self.start;
        self.sides
            .iter()
            .map(|side| {
                let (curve, to) =
                    match *side {
                        LineEndSide::Line { to } => (LineEndCurve::Line { from, to }, to),
                        // Three points on one line fix no circle: the side is then straight.
                        LineEndSide::Arc { through, to } => {
                            let curve = elliptical_arc(from, through, to, 0.0, 1.0).map_or(LineEndCurve::Line { from, to }, |arc| {
                                LineEndCurve::Arc { centre: arc.center, radius: arc.radii.x, start: arc.start_angle, sweep: arc.sweep }
                            });
                            (curve, to)
                        }
                    };
                from = to;
                curve
            })
            .collect()
    }

    /// The outline as a path, the arcs as cubic curves.
    pub fn path(&self) -> BezPath {
        let mut path = BezPath::new();
        path.move_to(self.start);
        for curve in self.curves() {
            curve.append_to(&mut path);
        }
        if self.closed {
            path.close_path();
        }
        path
    }

    /// The outline as the corners of a polyline that stays within `tolerance` of it; a closed one ends at its start.
    pub fn points(&self, tolerance: f64) -> Vec<Point> {
        let mut out = Vec::new();
        kurbo::flatten(self.path(), tolerance, |element| {
            if let PathEl::MoveTo(p) | PathEl::LineTo(p) = element {
                out.push(p);
            }
        });
        out
    }
}
