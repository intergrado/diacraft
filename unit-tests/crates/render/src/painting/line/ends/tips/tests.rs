//! Which ends of a path's lines take a mark.

use kurbo::{Affine, Point};

use super::Tips;

#[test]
fn a_tip_is_found_among_many_that_share_its_x_and_a_point_beside_it_is_not() {
    let begins: Vec<Point> = (0..1_000).map(|i| Point::new(2.0, f64::from(i) * 0.01)).collect();
    let tips = Tips::new(begins, vec![Point::new(5.0, 5.0)]);
    assert!(tips.begins_at(Point::new(2.0, 5.0)) && tips.begins_at(Point::new(2.0 + 4.0e-7, 5.0 - 4.0e-7)));
    assert!(!tips.begins_at(Point::new(2.0, 5.005)) && !tips.begins_at(Point::new(2.001, 5.0)));
    assert!(tips.ends_at(Point::new(5.0, 5.0)) && !tips.begins_at(Point::new(5.0, 5.0)));
}

#[test]
fn a_tip_on_the_edge_of_a_square_is_found_from_both_sides_and_in_another_frame() {
    let tips = Tips::new(vec![Point::new(1.0e-6, -1.0e-6)], Vec::new());
    for d in [-3.0e-7, 3.0e-7] {
        assert!(tips.begins_at(Point::new(1.0e-6 + d, -1.0e-6 - d)), "{d}");
    }
    let placed = tips.placed(Affine::translate((3.0, 4.0)));
    assert!(placed.begins_at(Point::new(3.000_001, 3.999_999)) && !placed.begins_at(Point::new(1.0e-6, -1.0e-6)));
}
