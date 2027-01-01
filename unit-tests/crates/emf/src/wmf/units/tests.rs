use super::*;

#[test]
fn a_small_part_has_1440_units_to_the_inch() {
    let u = Units::new(2.0104, 1.0104);
    assert_eq!((u.inch, u.window), (1440, [2895, 1455]));
    assert_eq!(u.per_pixel, 15.0);
}

#[test]
fn a_part_whose_side_would_pass_16_bits_has_fewer() {
    assert_eq!((Units::new(60.0, 40.0).inch, Units::new(60.0, 40.0).window), (546, [32760, 21840]));
    // 200 in, the most an EMF holds.
    assert_eq!(Units::new(1.0, 200.0).inch, 163);
    // 32,767 units are 22.75486 in.
    assert_eq!(Units::new(22.754, 1.0).inch, 1440);
    assert_eq!(Units::new(22.755, 1.0).inch, 1439);
}

#[test]
fn a_part_of_almost_nothing_still_has_a_window() {
    assert_eq!(Units::new(1.0e-9, 1.0e-9).window, [1, 1]);
}
