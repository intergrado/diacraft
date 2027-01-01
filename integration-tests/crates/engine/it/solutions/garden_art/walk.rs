//! A closed path of the crops' art as the segments it walks: its bridges, which it walks twice, and what it fills.

use std::collections::{BTreeMap, BTreeSet};

use super::inside;

/// A segment of a path, its ends in order.
pub type Segment = ((i64, i64), (i64, i64));

/// The points of `ring` in units of the fourth decimal, so that the geometry below is exact.
#[expect(clippy::cast_possible_truncation, reason = "a path point lies within a few dozen units, so its ten-thousandths fit i64")]
pub fn units(ring: &[(f64, f64)]) -> Vec<(i64, i64)> {
    ring.iter().map(|(x, y)| ((x * 10_000.0).round() as i64, (y * 10_000.0).round() as i64)).collect()
}

/// The segments of a closed path that are walked twice (its bridges), as the path holds them, with the number of times each is walked.
pub fn doubled(path: &[(i64, i64)]) -> Vec<(Segment, usize)> {
    let mut walked: BTreeMap<Segment, usize> = BTreeMap::new();
    for (i, a) in path.iter().enumerate() {
        let b = path[(i + 1) % path.len()];
        if *a != b {
            *walked.entry((*a, b)).or_insert(0) += 1;
        }
    }
    let mut out: Vec<(Segment, usize)> = Vec::new();
    let mut seen: BTreeSet<Segment> = BTreeSet::new();
    for (i, a) in path.iter().enumerate() {
        let b = path[(i + 1) % path.len()];
        if *a == b {
            continue;
        }
        let (there, back) = ((*a, b), (b, *a));
        let (Some(&forward), Some(&reverse)) = (walked.get(&there), walked.get(&back)) else { continue };
        // Report each bridge once, as the path first takes it, so that a segment walked twice the same way is no bridge.
        let pair = if there <= back { there } else { back };
        if seen.insert(pair) {
            out.push((there, forward + reverse));
        }
    }
    out
}

/// Whether the odd-crossings rule fills the point, in floating units.
#[expect(clippy::cast_precision_loss, reason = "a path point is a small coordinate, exact in f64")]
pub fn filled(p: (f64, f64), path: &[(i64, i64)]) -> bool {
    let ring: Vec<(f64, f64)> = path.iter().map(|&(x, y)| (x as f64, y as f64)).collect();
    inside(p, &ring)
}

/// Whether both sides of the segment, a thousandth of a unit off its middle, are filled.
#[expect(clippy::cast_precision_loss, reason = "a path point is a small coordinate, exact in f64")]
pub fn filled_both_sides(a: (i64, i64), b: (i64, i64), path: &[(i64, i64)]) -> bool {
    let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
    let length = (dx * dx + dy * dy).sqrt();
    let middle = ((a.0 + b.0) as f64 / 2.0, (a.1 + b.1) as f64 / 2.0);
    let off = |side: f64| (middle.0 - side * dy / length * 1e-3, middle.1 + side * dx / length * 1e-3);
    filled(off(1.0), path) && filled(off(-1.0), path)
}
