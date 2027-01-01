use super::*;

/// Every guard and every three lifelines from left to right on a grid of quarters of an inch: a guard that is moved is clear of all three, just right of one it was too near to, and one that
/// stays has no width, is clear, or would be too near to the next lifeline there.
#[test]
fn a_guard_that_is_moved_is_clear_of_all_three_lifelines() {
    let quarters = |n: i32| f64::from(n) * 0.25;
    let edges = (0..8).flat_map(|a| (a..8).map(move |b| (a, b)));
    let mut moved = 0;
    for first in edges.clone() {
        for second in edges.clone().filter(|span| span.0 > first.1) {
            for third in edges.clone().filter(|span| span.0 > second.1) {
                let columns = [first, second, third].map(|(near, far)| (quarters(near), quarters(far)));
                for (place, width) in (-3..9).flat_map(|place| (0..9).map(move |width| (quarters(place), quarters(width)))) {
                    let is_near = |at: f64, span: &(f64, f64)| span.1 > at - 0.099 && span.0 < at + width + 0.099;
                    let near: Vec<usize> = (0..3).filter(|n| is_near(place, &columns[*n])).collect();
                    let got = beside_lifeline(place, width, &columns);
                    let beside = near.first().map(|n| columns[*n].1 + GUARD_ROOM);
                    let wanted = beside.filter(|at| width > 0.0 && !columns.iter().any(|span| is_near(*at, span)));
                    assert_eq!(got, wanted, "{columns:?} {place} {width}");
                    moved += usize::from(got.is_some());
                }
            }
        }
    }
    assert!(moved > 1_000, "{moved}");
}
