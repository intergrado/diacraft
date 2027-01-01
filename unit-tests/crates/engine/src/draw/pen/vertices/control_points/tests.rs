use super::*;

fn ellipse() -> CRow {
    CRow::Ellipse { centre: Point::new(2.0, 1.5), first: Point::new(3.0, 1.5), second: Point::new(2.0, 2.0) }
}

#[test]
fn the_four_points_of_an_ellipse_are_the_two_ends_it_holds_and_the_two_across_its_centre() {
    let ends = points_of(&ellipse());
    assert_eq!(ends, [Point::new(3.0, 1.5), Point::new(2.0, 2.0), Point::new(1.0, 1.5), Point::new(2.0, 1.0)]);
}

#[test]
fn an_end_across_the_centre_moves_the_end_the_row_holds_the_other_way() {
    let CRow::Ellipse { first, second, .. } = with_point(&ellipse(), 3, Point::new(0.0, 1.5)).unwrap() else { panic!("an ellipse") };
    assert!((first - Point::new(4.0, 1.5)).hypot() < 1e-12, "{first:?}");
    assert!((second - Point::new(2.0, 2.0)).hypot() < 1e-12, "{second:?}");
}

#[test]
fn an_oblique_ellipse_keeps_the_axis_that_was_not_dragged() {
    let oblique = CRow::Ellipse { centre: Point::new(0.0, 0.0), first: Point::new(2.0, 0.0), second: Point::new(1.0, 1.0) };
    let CRow::Ellipse { first, second, .. } = with_point(&oblique, 1, Point::new(3.0, 1.0)).unwrap() else { panic!("an ellipse") };
    assert_eq!((first, second), (Point::new(3.0, 1.0), Point::new(1.0, 1.0)));
}

#[test]
fn a_number_that_is_no_point_of_the_row_is_no_edit() {
    assert!(with_point(&ellipse(), 0, Point::new(1.0, 1.0)).is_err());
    assert!(with_point(&ellipse(), 5, Point::new(1.0, 1.0)).is_err());
    assert!(with_point(&CRow::Line(Point::new(1.0, 1.0)), 1, Point::new(1.0, 1.0)).is_err());
}
