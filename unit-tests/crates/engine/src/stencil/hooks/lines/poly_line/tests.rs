use super::*;

/// The point Add Point puts on a straight stretch is its middle, and on a curve it is the point of the curve halfway along that piece.
#[test]
fn the_middle_of_the_last_stretch_is_on_the_line_or_on_the_curve() {
    let (before, last, end) = ((0.0, 0.0), (1.0, 1.0), (3.0, 0.0));
    assert_eq!(middle_of_the_last(before, last, end, false), (2.0, 0.5));
    // The Bézier piece from (1, 1) to (3, 0) at its half: the curve leaves (1, 1) by the stretch's share of the two lengths, √2 before and √5 after, and comes to (3, 0) by a sixth.
    let (x, y) = middle_of_the_last(before, last, end, true);
    let pull = 5.0_f64.sqrt() / (3.0 * (2.0_f64.sqrt() + 5.0_f64.sqrt()));
    let (first, second) = ((1.0 + 3.0 * pull, 1.0), (3.0 - 2.0 / 6.0, 1.0 / 6.0));
    let half = |a: f64, b: f64, c: f64, d: f64| (a + 3.0 * b + 3.0 * c + d) / 8.0;
    assert!((x - half(1.0, first.0, second.0, 3.0)).abs() < 1.0e-12, "{x}");
    assert!((y - half(1.0, first.1, second.1, 0.0)).abs() < 1.0e-12, "{y}");
    // A line of its two ends alone is straight.
    assert_eq!(middle_of_the_last((0.0, 0.0), (0.0, 0.0), (4.0, 0.0), true), (2.0, 0.0));
}

/// Every three places of a small grid, also on one another: the point of the curve is within 3/16 of the last stretch of its middle, mirrors and turns with the line, and grows with it.
#[test]
fn the_point_of_a_curve_is_near_the_middle_of_the_last_stretch_and_follows_the_line() {
    let grid = || [-3.0, 0.0, 1.0, 2.5, 5.0].into_iter().flat_map(|x| [-3.0, 0.0, 1.0, 2.5, 5.0].map(|y| (x, y)));
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9;
    for before in grid() {
        for last in grid() {
            for end in grid() {
                let got = middle_of_the_last(before, last, end, true);
                let straight = middle_of_the_last(before, last, end, false);
                assert_eq!(straight, ((last.0 + end.0) / 2.0, (last.1 + end.1) / 2.0));
                let (off, stretch) = ((got.0 - straight.0).hypot(got.1 - straight.1), (end.0 - last.0).hypot(end.1 - last.1));
                assert!(off <= stretch * 3.0 / 16.0 + 1.0e-12, "{before:?} {last:?} {end:?}: {off} off a stretch of {stretch}");
                // With no point before it the stretch is straight, and with one on its line the point is on that line.
                if before == last {
                    assert!(near(got, straight), "{before:?} {last:?} {end:?}: {got:?}");
                }
                let across = |p: (f64, f64)| (p.0 - last.0) * (end.1 - last.1) - (p.1 - last.1) * (end.0 - last.0);
                assert!(across(before) != 0.0 || across(got).abs() < 1.0e-9, "{before:?} {last:?} {end:?}: {got:?}");
                let turned = |p: (f64, f64)| (-p.1, p.0);
                assert!(near(middle_of_the_last(turned(before), turned(last), turned(end), true), turned(got)));
                let tenfold = |p: (f64, f64)| (p.0 * 10.0, p.1 * 10.0);
                assert!(near(middle_of_the_last(tenfold(before), tenfold(last), tenfold(end), true), tenfold(got)));
            }
        }
    }
}
