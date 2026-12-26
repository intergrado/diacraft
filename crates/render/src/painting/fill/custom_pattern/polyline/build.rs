//! The polyline of one subpath as it is made, element by element.

use kurbo::{PathEl, Point, Vec2};

use super::{MAX_LINE_POINTS, Polyline, SAME_POINT};
use crate::painting::line::dash::MITRE_LIMIT;

/// The cosine of the smallest turn that is a corner, 15 degrees: a joint that turns less belongs to a curve.
const CORNER: f64 = 0.965_925_826_289_068_3;

/// The polyline of one subpath as it is made.
pub(super) struct Build {
    line: Polyline,
    pub(super) start: Point,
    last: Point,
    /// The direction the first element set out in, for the turn of a closed line where it starts.
    setting_out: Option<Vec2>,
    /// The direction the last element left in, for the turn to the next.
    leaving: Option<Vec2>,
}

impl Build {
    pub(super) fn new(start: Point) -> Build {
        let line = Polyline { points: vec![start], at: vec![0.0], corners: Vec::new(), half_turns: Vec::new() };
        Build { line, start, last: start, setting_out: None, leaving: None }
    }

    /// Adds the point `p`; one that lies on the last is none.
    fn push(&mut self, p: Point) {
        let along = self.last.distance(p);
        if along <= SAME_POINT {
            return;
        }
        self.line.at.push(self.line.length() + along);
        self.line.points.push(p);
        self.last = p;
    }

    /// Notes that the next element sets out by `sets_out` and leaves by `leaves`: a corner where it turns from the one before.
    fn turn(&mut self, sets_out: Vec2, leaves: Vec2) {
        if self.leaving.is_some_and(|before| is_corner(before, sets_out)) {
            self.line.corners.push(self.line.points.len() - 1);
        }
        self.setting_out.get_or_insert(sets_out);
        self.leaving = Some(leaves);
    }

    pub(super) fn straight_to(&mut self, p: Point) {
        let way = p - self.last;
        if way.hypot() > SAME_POINT {
            self.turn(way, way);
            self.push(p);
        }
    }

    /// Adds the curve `el` of the points `controls`, flattened to `tolerance`, and says how many points it took; past [`MAX_LINE_POINTS`] with the `held` ones none is added.
    pub(super) fn curve_to(&mut self, el: PathEl, controls: &[Point], tolerance: f64, held: usize) -> usize {
        let from = self.last;
        let Some((sets_out, arrives)) = ways_of(from, controls) else { return 0 };
        self.turn(sets_out, arrives);
        let mut taken = 0usize;
        kurbo::flatten([PathEl::MoveTo(from), el], tolerance, |piece| {
            taken = taken.saturating_add(1);
            if let PathEl::LineTo(p) = piece
                && held.saturating_add(taken) <= MAX_LINE_POINTS
            {
                self.push(p);
            }
        });
        taken
    }

    /// The line with how it turns at each point worked out.
    pub(super) fn done(self) -> Polyline {
        let mut line = self.line;
        let closed = line.closes();
        if closed && matches!((self.leaving, self.setting_out), (Some(last), Some(first)) if is_corner(last, first)) {
            line.corners.insert(0, 0);
        }
        let ways: Vec<Vec2> = line.points.windows(2).filter_map(|e| if let &[a, b] = e { Some((b - a).normalize()) } else { None }).collect();
        let turn = |before: Option<&Vec2>, after: Option<&Vec2>| half_turn(*before?, *after?);
        let over = if closed { turn(ways.last(), ways.first()) } else { None };
        line.half_turns = (0..line.points.len()).map(|i| if i == 0 || i == ways.len() { over } else { turn(ways.get(i - 1), ways.get(i)) }).collect();
        line
    }
}

/// Whether a line that runs along `before` and then along `after` turns by a corner.
fn is_corner(before: Vec2, after: Vec2) -> bool {
    before.dot(after) < CORNER * before.hypot() * after.hypot()
}

/// The tangent of half the turn from the unit vector `before` to `after`, positive to the left; `None` for one whose mitre would be longer than a pen's.
fn half_turn(before: Vec2, after: Vec2) -> Option<f64> {
    let closing = 1.0 + before.dot(after);
    // A mitre is as long as one over the cosine of half the turn, whose square is half of `closing`.
    (closing * MITRE_LIMIT * MITRE_LIMIT >= 2.0).then(|| before.cross(after) / closing)
}

/// The ways a curve from `from` over `controls` sets out and arrives by, or `None` for one that goes nowhere.
fn ways_of(from: Point, controls: &[Point]) -> Option<(Vec2, Vec2)> {
    let end = *controls.last()?;
    let out = controls.iter().map(|p| *p - from).find(|way| way.hypot() > SAME_POINT)?;
    let before = controls.iter().rev().skip(1).chain([&from]);
    let arrives = before.map(|p| end - *p).find(|way| way.hypot() > SAME_POINT)?;
    Some((out, arrives))
}
