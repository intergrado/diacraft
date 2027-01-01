use egui::{Rect, pos2, vec2};

use super::*;

fn area() -> Rect {
    Rect::from_min_size(pos2(10.0, 20.0), vec2(800.0, 600.0))
}

fn shown() -> Rect {
    Rect::from_min_size(pos2(50.0, 30.0), vec2(80.0, 60.0))
}

#[test]
fn a_side_is_sized_from_the_side_opposite_it() {
    assert_eq!(Side::Right.half_of(shown(), 150.0), vec2(50.0, 0.0));
    assert_eq!(Side::Left.half_of(shown(), 30.0), vec2(50.0, 0.0));
    assert_eq!(Side::Bottom.half_of(shown(), 110.0), vec2(0.0, 40.0));
    assert_eq!(Side::Top.half_of(shown(), 10.0), vec2(0.0, 40.0));
}

#[test]
fn a_side_dragged_past_the_opposite_side_stops_at_a_hair() {
    assert_eq!(Side::Right.half_of(shown(), -500.0), vec2(0.0005, 0.0));
    assert_eq!(Side::Top.half_of(shown(), 500.0), vec2(0.0, 0.0005));
}

#[test]
fn the_anchor_is_the_middle_of_the_areas_opposite_side() {
    assert_eq!(Side::Left.anchor(area()), area().right_center());
    assert_eq!(Side::Right.anchor(area()), area().left_center());
    assert_eq!(Side::Top.anchor(area()), area().center_bottom());
    assert_eq!(Side::Bottom.anchor(area()), area().center_top());
}
