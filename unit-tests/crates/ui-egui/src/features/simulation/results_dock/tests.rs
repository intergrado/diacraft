use super::*;

#[test]
fn the_drawing_keeps_a_third_of_the_height() {
    assert_eq!(sizes(600.0, 600.0), (266.0, 100.0, 340.0));
    assert_eq!(sizes(200.0, 600.0), (100.0, 100.0, 100.0), "the panel keeps its least height");
    assert_eq!(sizes(f32::INFINITY, f32::NAN), (100.0, 100.0, 100.0));
}
