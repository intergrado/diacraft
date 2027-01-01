//! A route goes round the boxes of the shapes its ends are glued to, and not through them (`docs/commands/connectors.md` "Round
//! the glued shapes").
//!
//! A connection point faces a way ([`crate::draw::read::ConnectionPoint`]) that a flip or a turn can carry to the far side of its shape, so rules 1
//! to 6 of [`crate::draw::route`] may lay a leg across it. Here the two boxes are known: a route that enters neither is kept, else
//! the shortest clear candidate wins by length and [`Lengths::bend`] for each bend, the first of a tie. An end inside its box, or leaving it
//! inwards, has no box to leave, and with no clear candidate the route of rules 1 to 6 stands. The two boxes are the only obstacles here.

mod by_halves;

pub(super) use by_halves::by_halves;

use crate::draw::line_end::{Leg, length_along};
use crate::draw::route::{self, Dir, Lengths, P, ZlegEnd, directions, dot, flaws, keeps_ways, near, step, sub, tidy};

/// A leg that only grazes a box, or touches its edge, is not inside it.
const INSET: f64 = 1.0e-6;

/// How far a middle leg of a way round keeps from the boxes, in paper inches (the specifications' `LineToNode` of a quarter-inch page is 0.125):
/// it lies on a line a [`Lengths::jog`] from a box's edge, and a line nearer than this is no candidate. A right-angle line whose standoff is
/// shorter keeps the standoff.
pub(super) const CLEARANCE: f64 = 0.125;

/// What a way round keeps to: the boxes it may not enter, and the legs of the lines its ends stand on, which it runs along as little as it can.
pub(super) struct Kept<'a> {
    pub(super) boxes: Vec<&'a Quad>,
    pub(super) lines: &'a [Leg],
}

/// A shape's box on the page: its four corners, in order round it (either way).
pub type Quad = [P; 4];

/// Twice the area of a box of four corners in order round it: more than 0 where they run counterclockwise, less than 0 clockwise.
pub(in crate::draw) fn twice_the_area(quad: &Quad) -> f64 {
    (0..4).map(|i| quad[i].0 * quad[(i + 1) % 4].1 - quad[(i + 1) % 4].0 * quad[i].1).sum()
}

/// The points of a route that stays out of the boxes of its begin and end: [`route::route`], the middle leg of a Z near `near_end`, or the shortest way round when that enters one.
pub fn route_clear(
    b: P,
    bdir: Option<Dir>,
    e: P,
    edir: Option<Dir>,
    [begin_box, end_box]: [Option<&Quad>; 2],
    near_end: Option<ZlegEnd>,
    lengths: &Lengths,
) -> Vec<P> {
    let plain = route::route(b, bdir, e, edir, near_end, lengths);
    if !(b.0.is_finite() && b.1.is_finite() && e.0.is_finite() && e.1.is_finite()) || near(b, e) {
        return plain;
    }
    let (u, v) = directions(b, bdir, e, edir);
    kept_clear(plain, (b, u), (e, v), [begin_box, end_box], lengths)
}

/// The route `plain` between two ends, each at its place and leaving by its way, or the shortest way round the boxes of the ends when it enters one, if there is such a way.
pub(super) fn kept_clear(plain: Vec<P>, (b, u): (P, Dir), (e, v): (P, Dir), boxes: [Option<&Quad>; 2], lengths: &Lengths) -> Vec<P> {
    let kept = Kept { boxes: obstacles(boxes, (b, u), (e, v)), lines: &[] };
    if kept.boxes.is_empty() || clear(&plain, &kept.boxes, 0.0) {
        return plain;
    }
    around(b, u, e, v, &kept, lengths).unwrap_or(plain)
}

/// The boxes of the two ends, each at its place and leaving by its way, that are obstacles: not one that its end is inside of, or leaves inwards.
pub(super) fn obstacles([begin_box, end_box]: [Option<&Quad>; 2], (b, u): (P, Dir), (e, v): (P, Dir)) -> Vec<&Quad> {
    [begin_box.filter(|q| leaves(q, b, u)), end_box.filter(|q| leaves(q, e, v))].into_iter().flatten().collect()
}

/// Whether an end on `quad` can leave it along `out`: it is not inside the box, and a step out is not either.
fn leaves(quad: &Quad, at: P, out: Dir) -> bool {
    !inside(quad, at, INSET) && !inside(quad, step(at, out, 1.0e-3), INSET)
}

/// Whether a leg of `points` goes through a shape the route is glued to: the boxes of the shapes at the begin `b` and the end `e` (leaving out a box its end is
/// inside of, or leaves inwards: that box is no obstacle, as in [`route_clear`]), and the route held to them as [`route_clear`] holds a route it makes.
/// A connector set to reroute on crossover (or as needed) is routed again when this is so.
pub fn crosses(points: &[P], b: P, bdir: Option<Dir>, e: P, edir: Option<Dir>, begin_box: Option<&Quad>, end_box: Option<&Quad>) -> bool {
    if points.len() < 2 || !(b.0.is_finite() && b.1.is_finite() && e.0.is_finite() && e.1.is_finite()) {
        return false;
    }
    let (u, v) = directions(b, bdir, e, edir);
    let boxes = obstacles([begin_box, end_box], (b, u), (e, v));
    !boxes.is_empty() && !clear(points, &boxes, 0.0)
}

/// Whether `p` is inside the box, or on its border.
pub(super) fn holds(quad: &Quad, p: P) -> bool {
    inside(quad, p, -1.0e-9)
}

/// Whether `p` is inside the box by more than `margin` (a distance).
fn inside(quad: &Quad, p: P, margin: f64) -> bool {
    let Some(sign) = winding(quad) else { return false };
    (0..4).all(|i| {
        let (a, b) = (quad[i], quad[(i + 1) % 4]);
        let edge = sub(b, a);
        let length = edge.0.hypot(edge.1);
        length > 0.0 && sign * (edge.0 * (p.1 - a.1) - edge.1 * (p.0 - a.0)) / length > margin
    })
}

/// 1 for a box whose corners go counterclockwise, -1 clockwise, `None` for one of no area.
fn winding(quad: &Quad) -> Option<f64> {
    let area = twice_the_area(quad);
    (area.is_finite() && area.abs() > 1.0e-12).then(|| area.signum())
}

/// Whether the segment `a` to `b` goes into the box grown by `margin` on every side (a distance).
fn enters_beyond(a: P, b: P, quad: &Quad, margin: f64) -> bool {
    enters_grown(a, b, quad, |_| margin)
}

/// Whether the leg `a` to `b` runs along the box nearer to it than `off`, a distance for upright legs and one for level ones, or goes into it. A box ahead of the leg or behind it is not near.
fn runs_near(a: P, b: P, quad: &Quad, off: P) -> bool {
    let off = if (a.0 - b.0).abs() < (a.1 - b.1).abs() { (off.0, 0.0) } else { (0.0, off.1) };
    enters_grown(a, b, quad, |side| dot((side.0.abs(), side.1.abs()), off))
}

/// Whether the segment `a` to `b` goes into the box, each side of it moved out by the distance that `margin` gives for the side's normal.
fn enters_grown(a: P, b: P, quad: &Quad, margin: impl Fn(P) -> f64) -> bool {
    let Some(sign) = winding(quad) else { return false };
    let d = sub(b, a);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for i in 0..4 {
        let (p, q) = (quad[i], quad[(i + 1) % 4]);
        let edge = sub(q, p);
        let length = edge.0.hypot(edge.1);
        if length <= 0.0 {
            continue;
        }
        // The side's normal pointing in, and how far inside the side the segment starts and how fast it goes in.
        let n = (-edge.1 / length * sign, edge.0 / length * sign);
        let start = dot(n, sub(a, p)) + margin(n) - INSET;
        let rate = dot(n, d);
        if rate.abs() < 1.0e-15 {
            if start < 0.0 {
                return false;
            }
            continue;
        }
        let at = -start / rate;
        if rate > 0.0 { from = from.max(at) } else { to = to.min(at) }
    }
    to - from > 1.0e-9
}

/// Whether no leg of the route enters any of the boxes grown by `margin`; the first and the last leg, which stand on the boxes of their ends, are held
/// to the boxes themselves.
pub(super) fn clear(points: &[P], boxes: &[&Quad], margin: f64) -> bool {
    let last = points.len().saturating_sub(2);
    points.windows(2).enumerate().all(|(i, w)| {
        let margin = if i == 0 || i == last { 0.0 } else { margin };
        boxes.iter().all(|quad| !enters_beyond(w[0], w[1], quad, margin))
    })
}

/// The level box of the points (a box's four corners, a route's): left, bottom, right, top.
pub(in crate::draw) fn extent(points: &[P]) -> (f64, f64, f64, f64) {
    points
        .iter()
        .fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)))
}

/// The lines a middle leg may lie on, in the order they are tried: the middle between the two standoff points, each standoff point's own, a standoff
/// past each box's edges, and past both standoff points. `low` and `high` pick the box edges of one axis.
fn lines(a: f64, c: f64, boxes: &[&Quad], span: impl Fn(&Quad) -> (f64, f64), jog: f64) -> Vec<f64> {
    let mut out = vec![(a + c) / 2.0, a, c];
    for quad in boxes {
        let (low, high) = span(quad);
        out.push(high + jog);
        out.push(low - jog);
    }
    out.push(a.max(c) + jog);
    out.push(a.min(c) - jog);
    let mut kept: Vec<f64> = Vec::with_capacity(out.len());
    for line in out {
        if line.is_finite() && !kept.iter().any(|k| (k - line).abs() < 1.0e-9) {
            kept.push(line);
        }
    }
    kept
}

/// The shortest clear route of the family: out of each end by a standoff, then three middle legs (across, along, across, or the reverse) on the
/// ends' own lines, the middle between them, or a standoff past each box and past both ends. The full standoff at both ends is tried first, and a
/// half one where that finds nothing.
pub(super) fn around(b: P, u: Dir, e: P, v: Dir, kept: &Kept<'_>, lengths: &Lengths) -> Option<Vec<P>> {
    let (out, back) = (lengths.standoff(u), lengths.standoff(v));
    [(out, back), (out / 2.0, back), (out, back / 2.0), (out / 2.0, back / 2.0)]
        .into_iter()
        .find_map(|stubs| shortest((b, u), (e, v), kept, stubs, lengths, |points| clear(points, &kept.boxes, lengths.clearance)))
}

/// The route of the family that costs least, out of the two ends, each at its place and leaving by its way, by `out` and `back`, of those that `is_free` takes.
fn shortest(
    (b, u): (P, Dir),
    (e, v): (P, Dir),
    kept: &Kept<'_>,
    (out, back): (f64, f64),
    lengths: &Lengths,
    is_free: impl Fn(&[P]) -> bool,
) -> Option<Vec<P>> {
    let boxes = kept.boxes.as_slice();
    let (bs, es) = (step(b, u, out), step(e, v, back));
    let xs = lines(
        bs.0,
        es.0,
        boxes,
        |q| {
            let x = extent(q);
            (x.0, x.2)
        },
        lengths.jog.0,
    );
    let ys = lines(
        bs.1,
        es.1,
        boxes,
        |q| {
            let x = extent(q);
            (x.1, x.3)
        },
        lengths.jog.1,
    );
    let mut best: Option<(f64, f64, Vec<P>)> = None;
    let mut consider = |points: Vec<P>| {
        let points = tidy(points);
        if !keeps_ways(&points, u, v) || flaws(&points) > 0 || !is_free(&points) {
            return;
        }
        let (along, price) = (length_along(&points, kept.lines), lengths.price(&points));
        let is_better = |least: f64, cheapest: f64| along < least - 1.0e-9 || (along <= least + 1.0e-9 && price < cheapest - 1.0e-12);
        if best.as_ref().is_none_or(|(least, cheapest, _)| is_better(*least, *cheapest)) {
            best = Some((along, price, points));
        }
    };
    // Across, along, across: out of `bs` to a line `y`, along it to a line `x`, and across to `es`'s height.
    for &y in &ys {
        for &x in &xs {
            consider(vec![b, bs, (bs.0, y), (x, y), (x, es.1), es, e]);
        }
    }
    // Along, across, along.
    for &x in &xs {
        for &y in &ys {
            consider(vec![b, bs, (x, bs.1), (x, y), (es.0, y), es, e]);
        }
    }
    best.map(|(.., points)| points)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/route_clear/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/route_clear/kani_proofs.rs"]
mod kani_proofs;
