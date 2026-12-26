//! The boundary of a path gradient as a ring of points with a colour each.

use super::lerp;
use crate::geom::{Op, P};
use crate::model::RadialPaint;

/// The most points a ring has.
const MOST_POINTS: usize = 256;
/// The most pieces a curve is cut into.
const MOST_PIECES: u32 = 16;
/// How far a curve may be from the points along it, as a share of the boundary's longer side: half a pixel of the largest picture made of it.
const OFF_THE_CURVE: f64 = 1.0 / 500.0;
/// How far from an ellipse, as a share of its radius, a ring may be and still be one.
const OFF_THE_ELLIPSE: f64 = 5.0e-3;

/// The points of a boundary in order and the colour of each. A curve is points along it.
pub(super) struct Ring {
    pub(super) points: Vec<P>,
    pub(super) colors: Vec<[u8; 4]>,
    /// The boundary has more points than a ring: some were passed over, evenly.
    pub(super) thinned: bool,
}

/// A point of a ring and its colour.
type Spot = (P, [u8; 4]);

impl Ring {
    /// The ring of a boundary whose stored points have `colors`, in order: the last colour holds for the points after it. A curve's points run evenly
    /// from the colour of the point it starts at to that of the one it ends at. The figures of a path follow one another in one ring. `None` when a
    /// point is no number.
    pub(super) fn of(ops: &[Op], colors: &[[u8; 4]]) -> Option<Ring> {
        let color = |number: usize| colors.get(number).or(colors.last()).copied();
        let (mut ends, mut curves) = (0usize, 0usize);
        for op in ops {
            ends += usize::from(!matches!(op, Op::Z));
            curves += usize::from(matches!(op, Op::C(..)));
        }
        let pieces = u32::try_from(MOST_POINTS.saturating_sub(ends - curves).checked_div(curves).unwrap_or(1)).unwrap_or(1).clamp(1, MOST_PIECES);
        let near = OFF_THE_CURVE * longer_side(ops);
        let mut ring = Ring { points: Vec::new(), colors: Vec::new(), thinned: ends > MOST_POINTS };
        let (mut number, mut passed) = (0usize, 0usize);
        let mut last: Option<Spot> = None;
        for op in ops {
            let (stored, end, curve) = match *op {
                Op::M(p) | Op::L(p) => (1, p, None),
                Op::C(a, c, e) => (3, e, Some((a, c))),
                Op::Z => continue,
            };
            let to = (end, color(number + stored - 1)?);
            // Of more points than a ring has, those stay at which the count of the kept goes up by one.
            let kept = !ring.thinned || (passed + 1) * MOST_POINTS / ends > passed * MOST_POINTS / ends;
            if kept {
                if let Some((a, c)) = curve {
                    ring.put_the_way(last.unwrap_or((a, color(number)?)), (a, c), to, (pieces, near));
                }
                ring.points.push(to.0);
                ring.colors.push(to.1);
            }
            last = Some(to);
            number += stored;
            passed += 1;
        }
        ring.points.iter().flatten().all(|v| v.is_finite()).then_some(ring)
    }

    /// Whether the ring goes round some area about `center`: one that is a point, or a line through the centre, has none to colour.
    pub(super) fn has_an_area(&self, center: P) -> bool {
        let (mut turned, mut size) = (0.0f64, 0.0f64);
        for (a, b) in self.edges() {
            let (a, b) = ([a[0] - center[0], a[1] - center[1]], [b[0] - center[0], b[1] - center[1]]);
            turned += (a[0] * b[1] - a[1] * b[0]).abs();
            size = size.max(a[0].abs()).max(a[1].abs());
        }
        size.is_finite() && turned.is_finite() && turned > size * size * 1.0e-9
    }

    pub(super) fn is_of_one_color(&self) -> bool {
        self.colors.iter().all(|c| Some(c) == self.colors.first())
    }

    /// Whether the ring goes once round `ellipse`, whose axes run across and down.
    pub(super) fn is(&self, ellipse: &RadialPaint) -> bool {
        let round = |p: P| [(p[0] - ellipse.center[0]) / ellipse.basis[0], (p[1] - ellipse.center[1]) / ellipse.basis[3]];
        let is_on_it = |p: P| (p[0].hypot(p[1]) - 1.0).abs() <= OFF_THE_ELLIPSE;
        let mut turned = 0.0f64;
        for (a, b) in self.edges().map(|(a, b)| (round(a), round(b))) {
            // The middle of an edge too: the corners of a square lie on a circle.
            if !(is_on_it(a) && is_on_it([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])) {
                return false;
            }
            turned += (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
        }
        (turned.abs() - std::f64::consts::TAU).abs() < 0.1
    }

    /// The edges, the last point's to the first among them.
    fn edges(&self) -> impl Iterator<Item = (P, P)> + '_ {
        self.points.iter().zip(self.points.iter().skip(1).chain(self.points.first())).map(|(a, b)| (*a, *b))
    }

    /// Puts the points along a curve between its two ends: as many as keep it `near` them, in no more than `most` pieces.
    fn put_the_way(&mut self, (p, from): Spot, (a, c): (P, P), (e, to): Spot, (most, near): (u32, f64)) {
        let bend = |x: P, y: P, z: P| (x[0] - 2.0 * y[0] + z[0]).hypot(x[1] - 2.0 * y[1] + z[1]);
        // A curve cut into n pieces is at most 3/4 of its bend over n² from them.
        let wanted = (0.75 * bend(p, a, c).max(bend(a, c, e)) / near).sqrt().ceil();
        let pieces = if wanted.is_finite() { (wanted as u32).clamp(1, most) } else { 1 };
        for t in (1..pieces).map(|i| f64::from(i) / f64::from(pieces)) {
            let s = 1.0 - t;
            let [w0, w1, w2, w3] = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
            self.points.push([w0 * p[0] + w1 * a[0] + w2 * c[0] + w3 * e[0], w0 * p[1] + w1 * a[1] + w2 * c[1] + w3 * e[1]]);
            self.colors.push(lerp(from, to, t));
        }
    }
}

/// The longer side of the box of the points where the ops end.
fn longer_side(ops: &[Op]) -> f64 {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for op in ops {
        if let Op::M(p) | Op::L(p) | Op::C(_, _, p) = *op {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
    }
    (hi[0] - lo[0]).max(hi[1] - lo[1])
}
