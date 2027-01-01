use super::{Spot, spot};

const SIZE: (f64, f64) = (0.1, 0.12);

fn assert_spot(found: Option<Spot>, share: f64, left: f64, at: (f64, f64)) {
    let found = found.expect("a way with a length");
    let close = |got: f64, want: f64| (got - want).abs() < 1.0e-9;
    assert!(close(found.share, share) && close(found.left, left), "{found:?}");
    assert!(close(found.at.0, at.0) && close(found.at.1, at.1), "{found:?}");
}

#[test]
fn a_text_stands_clear_of_the_mark_on_the_left_of_the_way_at_both_ends() {
    let level = [(0.0, 0.0), (2.0, 0.0)];
    assert_spot(spot(&level, false, 0.1, SIZE), 0.1, 0.11, (0.2, 0.11));
    assert_spot(spot(&level, true, 0.1, SIZE), 0.9, 0.11, (1.8, 0.11));
    // On an upright leg the height counts along the way and the width across it.
    let up = [(0.0, 0.0), (0.0, 2.0)];
    assert_spot(spot(&up, false, 0.1, SIZE), 0.105, 0.1, (-0.1, 0.21));
    assert_spot(spot(&up, true, 0.0, SIZE), 0.945, 0.1, (-0.1, 1.89));
}

#[test]
fn a_leg_that_is_too_short_puts_the_text_at_its_middle() {
    let bent = [(0.0, 0.0), (0.1, 0.0), (0.1, 0.9)];
    assert_spot(spot(&bent, false, 0.1, SIZE), 0.05, 0.11, (0.05, 0.11));
    // The legs beyond the first count in the share of the way.
    assert_spot(spot(&bent, true, 0.1, SIZE), 0.79, 0.1, (0.0, 0.69));
}

#[test]
fn points_on_one_line_are_one_leg_and_a_way_of_no_length_has_no_spot() {
    let through = [(0.0, 0.0), (0.05, 0.0), (2.0, 0.0)];
    assert_spot(spot(&through, false, 0.1, SIZE), 0.1, 0.11, (0.2, 0.11));
    assert_eq!(spot(&[(1.0, 1.0), (1.0, 1.0)], false, 0.1, SIZE), None);
    assert_eq!(spot(&[], true, 0.1, SIZE), None);
}
