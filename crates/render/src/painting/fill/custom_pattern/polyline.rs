//! A subpath flattened: its points, the length along it to each, and how it turns at each.

mod build;

use kurbo::{BezPath, PathEl, Point, Vec2};

use self::build::Build;
use super::leg::Leg;
use super::{Why, is_within_reach};

/// The most points a line's path is flattened to for laying copies along it: past it the line is solid.
const MAX_LINE_POINTS: usize = 100_000;

/// Two lengths along a line closer than this are one, in paper inches.
const SAME: f64 = 1.0e-9;
/// Two points closer than this are one, in paper inches.
const SAME_POINT: f64 = 1.0e-12;

/// A subpath flattened: its points, the length along it to each, and how it turns at each.
pub(super) struct Polyline {
    pub(super) points: Vec<Point>,
    pub(super) at: Vec<f64>,
    /// The points at which the path itself turns by a corner, and not a curve that was flattened, in the order of the line. A closed line that turns so where it starts has its first point here,
    /// and not its last.
    corners: Vec<usize>,
    /// The tangent of half the turn at each point, positive to the left. `None` at an end of an open line and at a turn too sharp for a mitre.
    half_turns: Vec<Option<f64>>,
}

impl Polyline {
    pub(super) fn length(&self) -> f64 {
        self.at.last().copied().unwrap_or(0.0)
    }

    /// Whether the line ends where it starts, so that the whole of it has no chord.
    pub(super) fn closes(&self) -> bool {
        self.points.len() > 2 && matches!((self.points.first(), self.points.last()), (Some(a), Some(b)) if a.distance(*b) <= SAME_POINT)
    }

    /// The point `s` along the line, on a closed one past its end too.
    pub(super) fn at(&self, s: f64) -> Point {
        let s = if s > self.length() && self.closes() { s - self.length() } else { s };
        let i = self.at.partition_point(|d| *d < s);
        if i == 0 {
            return self.points.first().copied().unwrap_or(Point::ZERO);
        }
        match (self.points.get(i - 1), self.points.get(i), self.at.get(i - 1), self.at.get(i)) {
            (Some(a), Some(b), Some(da), Some(db)) if db > da => a.lerp(*b, ((s - da) / (db - da)).clamp(0.0, 1.0)),
            _ => self.points.last().copied().unwrap_or(Point::ZERO),
        }
    }

    /// Whether the line turns by a corner between the lengths `from` and `to` along it.
    pub(super) fn turns_within(&self, from: f64, to: f64) -> bool {
        // The corners are in the order of the line: only the first one past `from` is asked, for a line may have as many corners as copies.
        let first = self.corners.partition_point(|i| self.at.get(*i).is_some_and(|at| *at <= from + SAME));
        self.corners.get(first).and_then(|i| self.at.get(*i)).is_some_and(|at| *at < to - SAME)
    }

    /// Lets what runs beside the line end square at each corner, as copies that are cut there do, and not on the line that halves the corner.
    pub(super) fn part_at_corners(&mut self) {
        let last = self.points.len().saturating_sub(1);
        for corner in self.corners.iter().copied() {
            for i in [corner, if corner == 0 { last } else { corner }] {
                if let Some(turn) = self.half_turns.get_mut(i) {
                    *turn = None;
                }
            }
        }
    }

    /// The leg of the line that begins at or before the length `s` along it: from corner to corner, and without end where the line has none. On a closed line the lengths go on round it.
    pub(super) fn leg_at(&self, s: f64) -> Leg {
        let (length, corners) = (self.length(), self.corners.len());
        let round = corners > 0 && self.closes();
        let lap = if round { ((s + SAME) / length).floor() * length } else { 0.0 };
        let corner = |i: usize| self.corners.get(i).and_then(|i| self.at.get(*i)).map(|at| at + lap);
        let next = self.corners.partition_point(|i| self.at.get(*i).is_some_and(|at| at + lap <= s + SAME));
        let from = match next.checked_sub(1) {
            None if round => corner(corners - 1).map(|at| at - length),
            before => before.and_then(corner),
        };
        let to = if round && next == corners { corner(0).map(|at| at + length) } else { corner(next) };
        Leg { from: from.unwrap_or(f64::NEG_INFINITY), to: to.unwrap_or(f64::INFINITY) }
    }

    /// The unit vector of the way the line runs at the length `s` along it.
    pub(super) fn way_at(&self, s: f64) -> Option<Vec2> {
        let edge = self.edge_at(s, true);
        let way = *self.points.get(edge + 1)? - *self.points.get(edge)?;
        (way.hypot() > 0.0).then(|| way.normalize())
    }

    /// Whether what reaches from `from` to `to` along the line, and `off` to its sides, lies along one straight edge of it, clear of the turns at the edge's ends.
    pub(super) fn is_straight(&self, from: f64, to: f64, off: f64) -> bool {
        let edge = self.edge_at(from, true);
        let (Some(start), Some(end)) = (self.at.get(edge), self.at.get(edge + 1)) else { return false };
        // An open end holds nothing back.
        let clear = |i: usize| match self.half_turns.get(i) {
            Some(Some(turn)) => off * turn.abs(),
            _ if self.is_open_end(i) => f64::NEG_INFINITY,
            _ => off,
        };
        from >= start + clear(edge) - SAME && to <= end - clear(edge + 1) + SAME
    }

    fn is_open_end(&self, i: usize) -> bool {
        (i == 0 || i + 1 == self.points.len()) && !self.closes()
    }

    /// The edge that holds the length `s`: the one ahead of a point for a way that runs `forward`, else the one behind it.
    fn edge_at(&self, s: f64, forward: bool) -> usize {
        let past = if forward { self.at.partition_point(|d| *d <= s + SAME) } else { self.at.partition_point(|d| *d < s - SAME) };
        past.saturating_sub(1).min(self.points.len().saturating_sub(2))
    }

    /// Where the point lies that is `along` from the start of the edge `edge` and `off` to its left. The lines beside two edges meet on the line that halves the corner between them, so that
    /// what runs beside the line turns the corner as the line does, and does not cross itself on the inside.
    fn beside(&self, edge: usize, along: f64, off: f64) -> Option<Point> {
        let (a, b) = (*self.points.get(edge)?, *self.points.get(edge + 1)?);
        let length = self.at.get(edge + 1)? - self.at.get(edge)?;
        let u = (b - a) / length;
        let low = self.half_turns.get(edge).copied().flatten().map(|turn| off * turn);
        let high = self.half_turns.get(edge + 1).copied().flatten().map(|turn| length - off * turn);
        let along = match (low, high) {
            // An edge shorter than the turns at its two ends take.
            (Some(low), Some(high)) if low > high => (low + high) / 2.0,
            (Some(low), _) if along <= SAME || along < low => low,
            (_, Some(high)) if along >= length - SAME || along > high => high,
            _ => along,
        };
        Some(a + u * along + Vec2::new(-u.y, u.x) * off)
    }

    /// Lays the straight piece from `a` to `b` along the line, each a length along it (`x`) and a distance to its left (`y`): `put` takes the points it runs through on paper, one on each side
    /// of every point of the line it passes, and says whether there is room for more.
    pub(super) fn lay(&self, a: Point, b: Point, put: &mut impl FnMut(Point) -> Result<(), Why>) -> Result<(), Why> {
        let (length, edges) = (self.length(), self.points.len().saturating_sub(1));
        if edges == 0 || !(length.is_finite() && length > 0.0) {
            return Err(Why::NoLength);
        }
        let forward = b.x >= a.x;
        // A closed line is walked round and round: `lap` is the length along it at which the round the piece is on starts.
        let round = self.closes();
        let mut lap = if !round {
            0.0
        } else if forward {
            ((a.x + SAME) / length).floor() * length
        } else {
            ((a.x - SAME) / length).ceil() * length - length
        };
        let mut edge = self.edge_at(a.x - lap, forward);
        let mut place = |edge: usize, s: f64, off: f64| match (self.at.get(edge), self.beside(edge, s, off)) {
            (Some(_), Some(p)) if p.is_finite() => put(p),
            _ => Err(Why::Unusable),
        };
        let start_of = |edge: usize| self.at.get(edge).copied().unwrap_or(0.0);
        place(edge, a.x - lap - start_of(edge), a.y)?;
        loop {
            let (next, turn) = if forward { (edge + 1, start_of(edge + 1)) } else { (edge, start_of(edge)) };
            let on_way = if forward { lap + turn < b.x - SAME } else { lap + turn > b.x + SAME };
            if !on_way || (!round && (next == 0 || next == edges)) {
                break;
            }
            let off = a.lerp(b, (lap + turn - a.x) / (b.x - a.x)).y;
            place(edge, if forward { turn - start_of(edge) } else { 0.0 }, off)?;
            (edge, lap) = match (forward, next) {
                (true, n) if n == edges => (0, lap + length),
                (true, n) => (n, lap),
                (false, 0) => (edges - 1, lap - length),
                (false, n) => (n - 1, lap),
            };
            place(edge, if forward { 0.0 } else { start_of(edge + 1) - start_of(edge) }, off)?;
        }
        place(edge, b.x - lap - start_of(edge), b.y)
    }
}

/// The subpaths of `path` as polylines true to `tolerance`, a closed one back to its start; at most [`MAX_LINE_POINTS`] points in all.
pub(super) fn polylines(path: &BezPath, tolerance: f64) -> Result<Vec<Polyline>, Why> {
    // A curve is flattened to the more pieces the larger it is.
    if !path.is_finite() || !is_within_reach(path.control_box()) {
        return Err(Why::Unusable);
    }
    let mut out: Vec<Polyline> = Vec::new();
    let mut now: Option<Build> = None;
    let mut points = 0usize;
    for el in path.elements().iter().copied() {
        points += 1;
        match (el, now.as_mut()) {
            (PathEl::MoveTo(p), _) => out.extend(now.replace(Build::new(p)).map(Build::done)),
            (_, None) => {}
            (PathEl::LineTo(p), Some(build)) => build.straight_to(p),
            (PathEl::QuadTo(a, b), Some(build)) => points += build.curve_to(el, &[a, b], tolerance, points),
            (PathEl::CurveTo(a, b, c), Some(build)) => points += build.curve_to(el, &[a, b, c], tolerance, points),
            (PathEl::ClosePath, Some(build)) => {
                let start = build.start;
                build.straight_to(start);
                // What follows with no move of its own is a subpath from the same point.
                out.extend(now.replace(Build::new(start)).map(Build::done));
            }
        }
        if points > MAX_LINE_POINTS {
            return Err(Why::TooMany);
        }
    }
    out.extend(now.map(Build::done));
    out.retain(|line| line.points.len() > 1);
    if out.iter().any(|line| !line.length().is_finite()) {
        return Err(Why::Unusable);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/fill/custom_pattern/polyline/tests.rs"]
mod tests;
