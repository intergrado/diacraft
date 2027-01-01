use super::*;

/// Every two sides between places of a grid of six by six: they cross exactly where the ends of each lie to both sides of the other, and then in a point that is on both, to a billionth.
#[test]
fn every_two_sides_of_a_grid_cross_where_the_ends_of_each_lie_to_both_sides_of_the_other() {
    type At = (i32, i32);
    let places: Vec<At> = (0..6).flat_map(|x| (0..6).map(move |y| (x, y))).collect();
    let point = |p: At| (f64::from(p.0), f64::from(p.1));
    let turn = |a: At, b: At, c: At| ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).signum();
    let mut crossed = 0;
    for (&a, &b) in places.iter().flat_map(|a| places.iter().map(move |b| (a, b))) {
        for (&c, &d) in places.iter().flat_map(|c| places.iter().map(move |d| (c, d))) {
            let apart = turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0;
            let got = crossing(point(a), point(b), point(c), point(d));
            assert_eq!(got.is_some(), apart, "{a:?} to {b:?} and {c:?} to {d:?}: {got:?}");
            let Some(p) = got else { continue };
            for (from, to) in [(point(a), point(b)), (point(c), point(d))] {
                let within = |v: f64, one: f64, other: f64| v >= one.min(other) - 1.0e-9 && v <= one.max(other) + 1.0e-9;
                assert!(side(from, to, p).abs() < 1.0e-9 && within(p.0, from.0, to.0) && within(p.1, from.1, to.1), "{a:?} {b:?} {c:?} {d:?}: {p:?}");
            }
            crossed += 1;
        }
    }
    assert!(crossed > 100_000, "{crossed}");
}
