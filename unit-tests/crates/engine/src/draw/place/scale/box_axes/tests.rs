use super::*;

/// Coordinates of many sizes, on a page and far past one.
const COORDINATES: [f64; 9] = [-1.0e6, -37.125, -1.0e-9, 0.0, 5.0e-324, 0.1, 8.5, 12_345.678_9, 1.0e6];

/// An angle of 0 leaves every point as it is, to the last bit, both ways. A -0 comes out as 0, which is the same place.
#[test]
fn an_angle_of_nothing_leaves_every_point_as_it_is_to_the_last_bit() {
    for angle in [0.0, -0.0] {
        let axes = BoxAxes::turned(angle);
        for p in COORDINATES.iter().flat_map(|x| COORDINATES.map(|y| (*x, y))) {
            for q in [axes.to_box(p), axes.to_page(p)] {
                assert_eq!((q.0.to_bits(), q.1.to_bits()), (p.0.to_bits(), p.1.to_bits()), "{p:?} to {q:?}");
            }
        }
        assert_eq!(axes.to_box((-0.0, -0.0)), (0.0, 0.0));
    }
}

/// At every hundredth of a radian for more than a turn both ways, there and back gives the point again to a hair, either way round, and two points are as far apart in the box as on the page.
#[test]
fn there_and_back_gives_the_point_again_and_keeps_every_distance() {
    for angle in (-700..=700).map(|n| f64::from(n) / 100.0) {
        let axes = BoxAxes::turned(angle);
        assert_eq!(axes.angle(), angle);
        for p in COORDINATES.iter().flat_map(|x| COORDINATES.map(|y| (*x, y))) {
            let hair = 1.0e-15 * (p.0.abs() + p.1.abs()) + f64::MIN_POSITIVE;
            for q in [axes.to_page(axes.to_box(p)), axes.to_box(axes.to_page(p))] {
                assert!((q.0 - p.0).abs() <= hair && (q.1 - p.1).abs() <= hair, "{angle}: {p:?} to {q:?}");
            }
            let (there, corner) = (axes.to_box(p), axes.to_box((3.0, 4.0)));
            let (on_page, in_box) = ((p.0 - 3.0).hypot(p.1 - 4.0), (there.0 - corner.0).hypot(there.1 - corner.1));
            assert!((on_page - in_box).abs() <= hair + 1.0e-14, "{angle}: {p:?}: {on_page} and {in_box}");
        }
    }
}

/// The corner that a turned box is given by is the lower left one: the box's own right runs along the angle, and its up a quarter turn on.
#[test]
fn the_sides_of_the_box_run_along_the_angle_and_a_quarter_turn_on() {
    let axes = BoxAxes::turned(std::f64::consts::FRAC_PI_6);
    let near = |p: P, x: f64, y: f64| (p.0 - x).abs() < 1.0e-12 && (p.1 - y).abs() < 1.0e-12;
    let half_of_root_3 = 0.75_f64.sqrt();
    assert!(near(axes.to_page((2.0, 0.0)), 2.0 * half_of_root_3, 1.0));
    assert!(near(axes.to_page((0.0, 2.0)), -1.0, 2.0 * half_of_root_3));
    assert!(near(axes.to_box((2.0 * half_of_root_3, 1.0)), 2.0, 0.0), "a point along the box's own right");
    assert!(near(axes.to_box((-1.0, 2.0 * half_of_root_3)), 0.0, 2.0), "and one along its up");
}
