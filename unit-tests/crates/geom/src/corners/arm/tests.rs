use super::*;

fn line(x: f64, y: f64) -> (CubicBez, f64) {
    let to = Point::new(x, y);
    (CubicBez::new(Point::ZERO, Point::ZERO.lerp(to, 1.0 / 3.0), Point::ZERO.lerp(to, 2.0 / 3.0), to), to.to_vec2().hypot())
}

#[test]
fn a_length_along_a_curve_is_found_again() {
    // A quarter of a circle of radius 1, and a cubic whose parameter runs unevenly.
    let quarter = CubicBez::new((1.0, 0.0), (1.0, 0.552_284_749_830_793_4), (0.552_284_749_830_793_4, 1.0), (0.0, 1.0));
    let uneven = CubicBez::new((0.0, 0.0), (0.1, 0.0), (0.2, 3.0), (3.0, 3.0));
    assert!((length_to(&quarter, 1.0) - std::f64::consts::FRAC_PI_2).abs() < 1.0e-3);
    for curve in [quarter, uneven] {
        let whole = length_to(&curve, 1.0);
        let arm = Arm::new([(curve, whole)].into_iter(), true, whole);
        for share in [0.01, 0.3, 0.5, 0.99] {
            assert!((length_to(&curve, arm.at_length(whole * share)) - whole * share).abs() < 1.0e-9, "{curve:?} at {share}");
        }
    }
}

#[test]
fn a_place_is_on_the_side_whatever_its_number() {
    let arm = Arm::new([line(1.0, 0.0), line(1.0, 0.0)].into_iter(), true, 1.5);
    for (number, piece, along) in [(-3.0, 0, 0.0), (0.25, 0, 0.25), (1.5, 1, 0.5), (2.0, 1, 1.0), (1.0e30, 1, 1.0), (f64::NAN, 0, 0.0)] {
        assert_eq!(arm.place(number), Place { piece, along }, "{number}");
    }
}
