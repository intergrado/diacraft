//! The fill of a ring that never yields to ear cutting: cut into horizontal bands by the even-odd rule, as the renderer fills a shape.

use std::collections::HashMap;

use super::{P, cut_ears};

/// The most corners a crossed ring's fill may add before it is left unfilled.
const MAX_NEW_CORNERS: usize = 65_536;

/// The points, triangles and place of each point that a crossed ring's bands are cut into.
struct Fill {
    points: Vec<P>,
    lookup: HashMap<(u64, u64), usize>,
    triangles: Vec<[usize; 3]>,
    limit: usize,
}

impl Fill {
    fn new(poly: &[P]) -> Option<Fill> {
        let mut lookup = HashMap::new();
        for (at, p) in poly.iter().enumerate() {
            if !finite(*p) {
                return None;
            }
            lookup.entry(bits(*p)).or_insert(at);
        }
        Some(Fill { points: poly.to_vec(), lookup, triangles: Vec::new(), limit: poly.len().saturating_add(MAX_NEW_CORNERS) })
    }

    /// The place of `p`, adding it when it is not there yet, while there is room and `work` for it.
    fn point(&mut self, p: P, work: &mut usize) -> Option<usize> {
        if !finite(p) || !spend(work, 1) {
            return None;
        }
        let key = bits(p);
        if let Some(&at) = self.lookup.get(&key) {
            return Some(at);
        }
        if self.points.len() >= self.limit {
            return None;
        }
        let at = self.points.len();
        self.points.push(p);
        self.lookup.insert(key, at);
        Some(at)
    }

    /// Adds the triangle `[a, b, c]` when it encloses an area.
    fn triangle(&mut self, [a, b, c]: [usize; 3]) {
        let (Some(&pa), Some(&pb), Some(&pc)) = (self.points.get(a), self.points.get(b), self.points.get(c)) else { return };
        if side(pa, pb, pc).abs() > 1.0e-12 {
            self.triangles.push([a, b, c]);
        }
    }
}

/// The points and triangles that fill a ring, cutting ears as [`super::triangulate`] does where that works, and cutting the whole ring into horizontal bands
/// where the ear cutting makes no triangle and would fan the rest.
pub(crate) fn fill_of(poly: &[P], work: &mut usize) -> (Vec<P>, Vec<[usize; 3]>) {
    let Some((triangles, remainder)) = cut_ears(poly, work) else { return (poly.to_vec(), Vec::new()) };
    if remainder.is_none() && same_area(poly, &triangles, unique_len(poly)) {
        return (poly.to_vec(), triangles);
    }
    bands(poly, work).unwrap_or_else(|| (poly.to_vec(), Vec::new()))
}

/// The whole ring cut into horizontal bands between every corner and crossing height, by the even-odd rule. `None` where there is no work or room left.
fn bands(poly: &[P], work: &mut usize) -> Option<(Vec<P>, Vec<[usize; 3]>)> {
    let n = unique_len(poly);
    if n < 3 {
        return None;
    }
    let ring = poly.get(..n)?;
    if ring.iter().any(|p| !finite(*p)) {
        return None;
    }
    let crossings = crossings(ring, work)?;
    let heights = heights(ring, &crossings);
    if heights.len() < 2 {
        return None;
    }
    let mut fill = Fill::new(poly)?;
    for pair in heights.windows(2) {
        let (Some(&y0), Some(&y1)) = (pair.first(), pair.get(1)) else { continue };
        if y1 <= y0 {
            continue;
        }
        // Each band looks at every side of the ring.
        if !spend(work, n) {
            return None;
        }
        band(ring, y0, y1, &mut fill, work)?;
    }
    let Fill { points, triangles, .. } = fill;
    Some((points, triangles))
}

/// How many corners the ring has, leaving off its closing repeat of the first.
fn unique_len(poly: &[P]) -> usize {
    if poly.len() > 1 && poly.first() == poly.last() { poly.len() - 1 } else { poly.len() }
}

/// Whether the triangles cover the ring's signed area, as ear cutting does on a simple ring (a bridge and a corner that encloses no area included), and not more: the corners of a ring that crosses itself can be cut into ears that cover another area.
fn same_area(poly: &[P], triangles: &[[usize; 3]], n: usize) -> bool {
    let at = |i: usize| poly.get(i).copied().unwrap_or((0.0, 0.0));
    let area2: f64 = (0..n).map(|i| at(i).0 * at((i + 1) % n).1 - at((i + 1) % n).0 * at(i).1).sum();
    let whole = area2.abs() / 2.0;
    let mut covered = 0.0;
    for t in triangles {
        let (Some(&a), Some(&b), Some(&c)) = (poly.get(t[0]), poly.get(t[1]), poly.get(t[2])) else { return false };
        covered += side(a, b, c).abs() / 2.0;
    }
    (covered - whole).abs() <= 1.0e-9 * (1.0 + covered.max(whole))
}

/// The proper crossings of two non-neighbouring sides of `ring`, each with the sides it joins, within `work` and the corner limit.
fn crossings(ring: &[P], work: &mut usize) -> Option<Vec<(usize, usize, P)>> {
    let n = ring.len();
    let mut found = Vec::new();
    for i in 0..n {
        let (Some(&a), Some(&b)) = (ring.get(i), ring.get((i + 1) % n)) else { continue };
        for j in i + 1..n {
            if j == i + 1 || (j + 1) % n == i {
                continue;
            }
            if !spend(work, 1) || found.len() >= MAX_NEW_CORNERS {
                return None;
            }
            let (Some(&c), Some(&d)) = (ring.get(j), ring.get((j + 1) % n)) else { continue };
            if let Some(p) = crossing(a, b, c, d) {
                if !finite(p) {
                    return None;
                }
                found.push((i, j, p));
            }
        }
    }
    Some(found)
}

/// The ordered heights of every corner and of every crossing, near-equal heights of one arithmetic place counted once.
fn heights(ring: &[P], crossings: &[(usize, usize, P)]) -> Vec<f64> {
    let mut ys: Vec<f64> = ring.iter().map(|p| p.1).chain(crossings.iter().map(|c| c.2.1)).collect();
    ys.sort_by(f64::total_cmp);
    let scale = ys.iter().fold(1.0_f64, |most, y| most.max(y.abs()));
    let apart = f64::EPSILON * 64.0 * scale;
    let mut out: Vec<f64> = Vec::with_capacity(ys.len());
    for y in ys {
        if out.last().is_none_or(|last| (y - last).abs() > apart) {
            out.push(y);
        }
    }
    out
}

/// One band of the fill between `y0` and `y1`: the filled spans of its middle height, each a trapezoid of two triangles.
fn band(ring: &[P], y0: f64, y1: f64, fill: &mut Fill, work: &mut usize) -> Option<()> {
    let y = y0 + (y1 - y0) * 0.5;
    if !(y > y0 && y < y1) {
        return None;
    }
    let mut hits = hits_at(ring, y)?;
    hits.sort_by(|one, other| one.0.total_cmp(&other.0));
    let (pairs, rest) = hits.as_chunks::<2>();
    if !rest.is_empty() {
        return None;
    }
    for &[left, right] in pairs {
        let (l0, r0) = (corner(ring, left.1, y0)?, corner(ring, right.1, y0)?);
        let (l1, r1) = (corner(ring, left.1, y1)?, corner(ring, right.1, y1)?);
        let bl = fill.point(l0, work)?;
        let br = fill.point(r0, work)?;
        let tr = fill.point(r1, work)?;
        let tl = fill.point(l1, work)?;
        fill.triangle([bl, br, tr]);
        fill.triangle([bl, tr, tl]);
    }
    Some(())
}

/// Where the sides of `ring` meet the horizontal line at `y`, each with its side's index.
fn hits_at(ring: &[P], y: f64) -> Option<Vec<(f64, usize)>> {
    let n = ring.len();
    let mut hits = Vec::new();
    for i in 0..n {
        let (Some(&a), Some(&b)) = (ring.get(i), ring.get((i + 1) % n)) else { continue };
        if (a.1 > y) != (b.1 > y) {
            let x = a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1);
            if !x.is_finite() {
                return None;
            }
            hits.push((x, i));
        }
    }
    Some(hits)
}

/// The point of the side `edge` of `ring` at height `y`, held to the side's ends where `y` is a hair past one of them.
fn corner(ring: &[P], edge: usize, y: f64) -> Option<P> {
    let n = ring.len();
    let (a, b) = (*ring.get(edge)?, *ring.get((edge + 1) % n)?);
    if a.1 == b.1 {
        return None;
    }
    let t = ((y - a.1) / (b.1 - a.1)).clamp(0.0, 1.0);
    let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    finite(p).then_some(p)
}

/// Where the two sides `a` to `b` and `c` to `d` cross each other, when both run through the point.
fn crossing(a: P, b: P, c: P, d: P) -> Option<P> {
    let (o1, o2, o3, o4) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
    if !(opposite(o1, o2) && opposite(o3, o4)) {
        return None;
    }
    let (rx, ry) = (b.0 - a.0, b.1 - a.1);
    let (sx, sy) = (d.0 - c.0, d.1 - c.1);
    let den = rx * sy - ry * sx;
    if !(den.is_finite() && den != 0.0) {
        return None;
    }
    let t = ((c.0 - a.0) * sy - (c.1 - a.1) * sx) / den;
    let p = (a.0 + t * rx, a.1 + t * ry);
    finite(p).then_some(p)
}

/// Twice the signed area of the triangle of `a`, `b` and `c`.
fn side(a: P, b: P, c: P) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// Whether `one` and `other` stand on opposite sides of zero.
fn opposite(one: f64, other: f64) -> bool {
    (one > 0.0 && other < 0.0) || (one < 0.0 && other > 0.0)
}

/// Whether both coordinates of `p` are finite.
fn finite(p: P) -> bool {
    p.0.is_finite() && p.1.is_finite()
}

/// The bits of both coordinates of `p`, for a map key.
fn bits(p: P) -> (u64, u64) {
    (p.0.to_bits(), p.1.to_bits())
}

/// Takes `amount` from `work`, answering whether it was there.
fn spend(work: &mut usize, amount: usize) -> bool {
    if *work < amount {
        return false;
    }
    *work -= amount;
    true
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/geom/crossed/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/geom/crossed/kani_proofs.rs"]
mod kani_proofs;
