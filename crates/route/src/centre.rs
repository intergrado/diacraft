//! Centring and tidying (§2.7). The search's route lies on the edges of grown boxes: of equal routes it took the first line. Each interior leg whose two neighbours run the
//! same way (the middle leg of a Z, a step of a staircase: a slide does not change the route's length or its bends) is slid across to the middle of the room it has, between
//! the nearest grown boxes. A leg whose neighbours run opposite ways (a U, the leg along a shape that is gone round) stays: a slide would make it longer. A leg next to such a
//! one turns late: it slides to the far end of its room in the way the route runs, the next grown box or the clearance before the end, and to the middle when
//! that is refused. A slide that would enter a box, or cost more in wires, is not made.

use crate::buckets::Obstacle;
use crate::geom::{EPS, Point, Rect};
use crate::grid::{Sc, Spent};
use crate::work::{Step, Work};

/// A box in the frame of a slide: `x` runs along the neighbouring legs and `y` across them.
#[derive(Clone, Copy, Debug)]
struct Zone {
    r: Rect,
    /// The neighbouring legs may run through it, and the middle leg may.
    pass_nb: bool,
    pass_mid: bool,
}

/// The frame of a slide: `u` along the neighbours' way `(dx, dy)`, `v` across it.
#[derive(Clone, Copy)]
struct Frame {
    dx: f64,
    dy: f64,
}

/// The cross positions of a slide's neighbouring legs and the room between its ends.
#[derive(Clone, Copy, Debug)]
struct Span {
    c0: f64,
    v1: f64,
    v3: f64,
    vlo: f64,
    vhi: f64,
    from: f64,
    to: f64,
}

/// An interior leg of a route, from point `at` to the next one.
#[derive(Clone, Copy)]
struct Inner {
    at: usize,
    /// It stands next to the leg along a shape that is gone round.
    turns_late: bool,
}

impl Frame {
    fn to(self, p: Point) -> (f64, f64) {
        (p.x * self.dx + p.y * self.dy, -p.x * self.dy + p.y * self.dx)
    }

    fn back(self, u: f64, v: f64) -> Point {
        Point::new(u * self.dx - v * self.dy, u * self.dy + v * self.dx)
    }
}

/// Takes out repeated points and the points between two legs that run the same way.
pub(crate) fn tidy(points: &mut Vec<Point>) {
    let mut out: Vec<Point> = Vec::with_capacity(points.len());
    for p in points.iter() {
        if out.last().is_some_and(|q| (q.x - p.x).abs() <= EPS && (q.y - p.y).abs() <= EPS) {
            continue;
        }
        out.push(*p);
        while out.len() >= 3 {
            let n = out.len();
            let (Some(a), Some(b), Some(c)) = (out.get(n - 3).copied(), out.get(n - 2).copied(), out.get(n - 1).copied()) else { break };
            let level = (a.y - b.y).abs() <= EPS && (b.y - c.y).abs() <= EPS && (b.x - a.x) * (c.x - b.x) > 0.0;
            let upright = (a.x - b.x).abs() <= EPS && (b.x - c.x).abs() <= EPS && (b.y - a.y) * (c.y - b.y) > 0.0;
            if !(level || upright) {
                break;
            }
            out.remove(out.len() - 2);
        }
    }
    *points = out;
}

/// The legs of a route, each as its way: `None` for a leg of no length or neither level nor upright.
fn way(a: Point, b: Point) -> Option<crate::geom::Dir> {
    use crate::geom::Dir;
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if dy.abs() <= EPS && dx.abs() > EPS {
        Some(if dx > 0.0 { Dir::Right } else { Dir::Left })
    } else if dx.abs() <= EPS && dy.abs() > EPS {
        Some(if dy > 0.0 { Dir::Up } else { Dir::Down })
    } else {
        None
    }
}

/// The way of leg `i` of the route.
fn leg_way(points: &[Point], i: usize) -> Option<crate::geom::Dir> {
    way(*points.get(i)?, *points.get(i.checked_add(1)?)?)
}

/// Whether leg `i` runs along a shape that is gone round: the legs before and after it run opposite ways.
fn goes_round(points: &[Point], i: usize) -> bool {
    let before = i.checked_sub(1).and_then(|before| leg_way(points, before));
    before.is_some_and(|before| leg_way(points, i + 1) == Some(before.opposite()))
}

/// Slides each interior leg of the route to its place in its room: the far end for one next to a leg along a shape that is gone round, else the middle. `begin_stub` and `end_stub`
/// are the lengths the first and last leg keep at their ends. `Err` when the work ran out (the route is then left as it is).
pub(crate) fn centre(points: &mut [Point], sc: &mut Sc<'_>, hits: &[Obstacle], begin_stub: f64, end_stub: f64, work: &mut Work) -> Result<(), Spent> {
    let n = points.len();
    if n < 4 {
        return Ok(());
    }
    for at in 1..n - 2 {
        let turns_late = goes_round(points, at - 1) || goes_round(points, at + 1);
        slide(points, Inner { at, turns_late }, sc, hits, begin_stub, end_stub, work)?;
    }
    Ok(())
}

fn slide(points: &mut [Point], leg: Inner, sc: &mut Sc<'_>, hits: &[Obstacle], begin_stub: f64, end_stub: f64, work: &mut Work) -> Result<(), Spent> {
    let (n, j) = (points.len(), leg.at);
    let (Some(a), Some(b), Some(c), Some(d)) =
        (points.get(j - 1).copied(), points.get(j).copied(), points.get(j + 1).copied(), points.get(j + 2).copied())
    else {
        return Ok(());
    };
    let (Some(d0), Some(d1), Some(d2)) = (way(a, b), way(b, c), way(c, d)) else { return Ok(()) };
    if d0 != d2 || d0.is_level() == d1.is_level() {
        return Ok(());
    }
    let (vx, vy) = d0.vector();
    let f = Frame { dx: vx, dy: vy };
    let zones = zones_in_frame(sc, hits, f, d0.is_level(), work)?;
    let ((s1, v1), (c0, _), (_, v3), (s2, _)) = (f.to(a), f.to(b), f.to(c), f.to(d));
    let is_last = j + 2 == n - 1;
    let from = s1 + if j == 1 { begin_stub } else { 0.0 };
    let to = s2 - if is_last { end_stub } else { 0.0 };
    let span = Span { c0, v1, v3, vlo: v1.min(v3), vhi: v1.max(v3), from, to };
    // With no clearance there is no gap to turn at: the leg keeps the middle of the room.
    let clearance = if d0.is_level() { sc.cx } else { sc.cy };
    let late = (leg.turns_late && clearance > EPS).then_some(if is_last { s2 - clearance } else { s2 });
    for to_c in places(&zones, span, late).into_iter().flatten() {
        if (to_c - c0).abs() <= 1.0e-12 {
            return Ok(());
        }
        // The legs beside it keep a length, and the slide enters no box.
        if to_c - s1 <= EPS || s2 - to_c <= EPS || !slide_is_clear(&zones, span, to_c) {
            continue;
        }
        let (nb, nc) = (f.back(to_c, v1), f.back(to_c, v3));
        if costs_the_wires_the_same(sc, [a, b, c, d], [a, nb, nc, d], work)? {
            put(points, j, nb, nc);
            return Ok(());
        }
    }
    Ok(())
}

/// Whether the three legs through `new` cost the wires what those through `old` do.
fn costs_the_wires_the_same(sc: &mut Sc<'_>, old: [Point; 4], new: [Point; 4], work: &mut Work) -> Result<bool, Spent> {
    if sc.wires.is_empty() {
        return Ok(true);
    }
    let mut cost =
        |[a, b, c, d]: [Point; 4]| -> Result<f64, Spent> { Ok(sc.wire_cost(a, b, work)? + sc.wire_cost(b, c, work)? + sc.wire_cost(c, d, work)?) };
    let (old, new) = (cost(old)?, cost(new)?);
    Ok((new - old).abs() <= 1.0e-12)
}

/// Puts the leg from point `j` to the next at `b` to `c`.
fn put(points: &mut [Point], j: usize, b: Point, c: Point) {
    if let Some(slot) = points.get_mut(j) {
        *slot = b;
    }
    if let Some(slot) = points.get_mut(j + 1) {
        *slot = c;
    }
}

fn zones_in_frame(sc: &Sc<'_>, hits: &[Obstacle], f: Frame, level: bool, work: &mut Work) -> Result<Vec<Zone>, Spent> {
    // The boxes in this frame, charged before they are read.
    let charge = hits.len() as u64;
    if !work.charge_for(Step::Line, charge) {
        return Err(Spent);
    }
    let mut zones = Vec::with_capacity(hits.len());
    for o in hits {
        work.walk(Step::Line, 1);
        if sc.is_exempt(o.id) {
            continue;
        }
        let z = sc.zone(o);
        let (p, q) = (f.to(Point::new(z.x0, z.y0)), f.to(Point::new(z.x1, z.y1)));
        let (nb, mid) = if level { (o.pass_level, o.pass_upright) } else { (o.pass_upright, o.pass_level) };
        zones.push(Zone { r: Rect { x0: p.0.min(q.0), y0: p.1.min(q.1), x1: p.0.max(q.0), y1: p.1.max(q.1) }, pass_nb: nb, pass_mid: mid });
    }
    Ok(zones)
}

/// The places a slide tries, in this order: for a leg that turns late the far end of its room, no farther than `late`, then the middle.
fn places(zones: &[Zone], span: Span, late: Option<f64>) -> [Option<f64>; 2] {
    let (lo, reach) = slide_bounds(zones, span);
    let far = late.map(|late| late.min(reach)).filter(|far| reach >= lo && *far >= lo - EPS).map(|far| far.max(lo));
    let hi = reach.min(span.to);
    [far, (lo <= hi).then_some((lo + hi) / 2.0)]
}

/// The room the boxes leave the leg: from the last one before it, or where the slide begins, to the first one past it, or without end.
fn slide_bounds(zones: &[Zone], span: Span) -> (f64, f64) {
    let (mut lo, mut hi) = (span.from, f64::INFINITY);
    for z in zones {
        let r = z.r;
        if !z.pass_mid && r.y0 < span.vhi && r.y1 > span.vlo {
            if r.x1 <= span.c0 + EPS {
                lo = lo.max(r.x1);
            } else if r.x0 >= span.c0 - EPS {
                hi = hi.min(r.x0);
            }
        }
        if !z.pass_nb {
            if span.v1 > r.y0 && span.v1 < r.y1 && r.x0 >= span.c0 - EPS && r.x1 > span.c0 {
                hi = hi.min(r.x0);
            }
            if span.v3 > r.y0 && span.v3 < r.y1 && r.x1 <= span.c0 + EPS && r.x0 < span.c0 {
                lo = lo.max(r.x1);
            }
        }
    }
    (lo, hi)
}

fn slide_is_clear(zones: &[Zone], span: Span, to_c: f64) -> bool {
    zones.iter().all(|z| {
        let r = z.r;
        let first = z.pass_nb || !(span.v1 > r.y0 && span.v1 < r.y1 && span.from < r.x1 && to_c > r.x0);
        let middle = z.pass_mid || !(to_c > r.x0 && to_c < r.x1 && span.vlo < r.y1 && span.vhi > r.y0);
        let last = z.pass_nb || !(span.v3 > r.y0 && span.v3 < r.y1 && to_c < r.x1 && span.to > r.x0);
        first && middle && last
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/route/src/centre/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/route/src/centre/kani_proofs.rs"]
mod kani_proofs;
