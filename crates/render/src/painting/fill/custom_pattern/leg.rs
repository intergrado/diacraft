//! A stretch of a line between two lengths along it, and what is left within it of a path laid along the line.

use kurbo::Point;

use super::bend::Flat;

/// Two lengths along a line closer than this are one, in paper inches.
const SAME: f64 = 1.0e-9;

/// A stretch of a line between two lengths along it, and what is left within it of a path laid along the line. Each point of such a path is a length along the line (`x`) and a distance to its
/// left (`y`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Leg {
    /// Infinite where the line has no corner on that side.
    pub(super) from: f64,
    pub(super) to: f64,
}

impl Leg {
    /// Every length along a line.
    pub(super) const ALL: Leg = Leg { from: f64::NEG_INFINITY, to: f64::INFINITY };

    /// The leg without the `gap` at each of its corners. It ends before it begins where the leg is shorter than its gaps.
    pub(super) fn clear_of(self, gap: f64) -> Leg {
        Leg { from: self.from + gap, to: self.to - gap }
    }

    /// Whether all that lies from `from` to `to` along the line is on the leg.
    pub(super) fn covers(self, from: f64, to: f64) -> bool {
        from >= self.from - SAME && to <= self.to + SAME
    }

    /// Whether anything that lies from `from` to `to` along the line can be on the leg.
    pub(super) fn meets(self, from: f64, to: f64) -> bool {
        self.from.max(from) <= self.to.min(to)
    }

    /// What the leg holds of the closed outline `points`, closed again along the leg's ends.
    pub(super) fn outline(self, points: Vec<Point>) -> Vec<Point> {
        if points.iter().all(|p| self.holds(*p)) {
            return points;
        }
        half(&half(&points, self.from, |x| x >= self.from), self.to, |x| x <= self.to)
    }

    /// What the leg holds of the way through `points`: the way itself where all of it is on the leg, else its pieces, which are open.
    pub(super) fn strokes(self, mut points: Vec<Point>, closed: bool) -> Flat {
        let Some(outside) = points.iter().position(|p| !self.holds(*p)) else { return vec![(points, closed)] };
        if closed {
            // Walked from a place outside the leg, no piece is cut where the way began.
            points.rotate_left(outside);
            points.extend(points.first().copied());
        }
        let mut out: Flat = Vec::new();
        let mut goes_on = false;
        for (a, b) in points.iter().copied().zip(points.iter().copied().skip(1)) {
            let Some((a, end)) = self.cut(a, b) else {
                goes_on = false;
                continue;
            };
            match out.last_mut() {
                Some((piece, _)) if goes_on => piece.push(end),
                _ => out.push((vec![a, end], false)),
            }
            goes_on = self.holds(b);
        }
        out
    }

    fn holds(self, p: Point) -> bool {
        p.x >= self.from && p.x <= self.to
    }

    /// What the leg holds of the straight piece from `a` to `b`; `None` for one that is outside it or comes to its end alone.
    fn cut(self, a: Point, b: Point) -> Option<(Point, Point)> {
        let (low, high) = (a.x.min(b.x), a.x.max(b.x));
        if low < self.from && high <= self.from || high > self.to && low >= self.to {
            return None;
        }
        let fitted = |p: Point| match p.x {
            x if x < self.from => crossing(a, b, self.from),
            x if x > self.to => crossing(a, b, self.to),
            _ => p,
        };
        Some((fitted(a), fitted(b)))
    }
}

/// The part of the closed outline `points` whose lengths along the line are `kept`, which are those to one side of `end`.
fn half(points: &[Point], end: f64, kept: impl Fn(f64) -> bool) -> Vec<Point> {
    let Some(mut before) = points.last().copied() else { return Vec::new() };
    let mut out = Vec::with_capacity(points.len());
    for p in points.iter().copied() {
        if kept(before.x) != kept(p.x) {
            out.push(crossing(before, p, end));
        }
        if kept(p.x) {
            out.push(p);
        }
        before = p;
    }
    out
}

/// The place at the length `s` on the way from `a` to `b`, which lie on either side of it.
fn crossing(a: Point, b: Point, s: f64) -> Point {
    Point::new(s, a.y + (b.y - a.y) * ((s - a.x) / (b.x - a.x)).clamp(0.0, 1.0))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/fill/custom_pattern/leg/tests.rs"]
mod tests;
