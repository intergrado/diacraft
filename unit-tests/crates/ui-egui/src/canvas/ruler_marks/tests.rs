use super::{Line, MIDDLE_LENGTH, MOST_DOTS, RulerMarks, dots, lines};

#[test]
fn the_places_of_a_box_are_its_two_edges_and_its_middle_on_each_axis() {
    let marks = RulerMarks::of((3.0, 4.0), (5.0, 5.0)).unwrap();
    assert_eq!((marks.x, marks.y), ([3.0, 4.0, 5.0], [4.0, 4.5, 5.0]));
}

#[test]
fn a_box_that_is_not_a_number_has_no_places() {
    assert_eq!(RulerMarks::of((f64::NAN, 0.0), (1.0, 1.0)), None);
    assert_eq!(RulerMarks::of((0.0, 0.0), (1.0, f64::INFINITY)), None);
}

#[test]
fn the_middle_line_is_shorter_than_the_two_edges() {
    let made = lines([10.0, 20.0, 30.0], (0.0, 100.0), 1.0);
    assert_eq!(made, [Line { pixel: 10.0, share: 1.0 }, Line { pixel: 20.0, share: MIDDLE_LENGTH }, Line { pixel: 30.0, share: 1.0 }]);
}

#[test]
fn places_that_fall_on_one_device_pixel_are_one_line_the_longer() {
    let made = lines([10.0, 10.2, 10.4], (0.0, 100.0), 2.0);
    assert_eq!(made, [Line { pixel: 20.0, share: 1.0 }]);
}

#[test]
fn a_place_off_the_ruler_has_no_line() {
    let made = lines([-1.0, 50.0, 100.0], (0.0, 100.0), 1.0);
    assert_eq!(made, [Line { pixel: 50.0, share: MIDDLE_LENGTH }]);
    assert!(lines([f32::NAN, 200.0, -5.0], (0.0, 100.0), 1.0).is_empty());
}

#[test]
fn a_line_is_dots_of_one_device_pixel_back_from_the_inner_edge() {
    let made: Vec<(f32, f32)> = dots(20.0, 20.0).collect();
    assert_eq!(made.len(), 10);
    assert_eq!((made.first(), made.last()), (Some(&(19.0, 20.0)), Some(&(1.0, 2.0))));
    assert!(made.iter().all(|(from, to)| (to - from - 1.0).abs() < 1.0e-6), "{made:?}");
    assert!(made.windows(2).all(|pair| (pair[0].1 - pair[1].1 - 2.0).abs() < 1.0e-6), "a dot, then a gap: {made:?}");
}

#[test]
fn a_hostile_length_asks_for_a_bounded_number_of_dots() {
    assert_eq!(dots(0.0, 1.0e9).count(), usize::from(MOST_DOTS));
    assert_eq!(dots(0.0, f32::NAN).count(), 0);
    assert_eq!(dots(0.0, -3.0).count(), 0);
}
