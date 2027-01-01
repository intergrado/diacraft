//! The nine seats of a tag's button, as all nine were read: the button is wholly on the side that each justify cell says.

use egui::{Rect, pos2};

use super::{SIDE, clear_of, has_place, seat};

/// The point of every case: (100, 100) points of the screen.
fn at(x_justify: u8, y_justify: u8) -> Rect {
    seat(pos2(100.0, 100.0), x_justify, y_justify)
}

fn square(left: f32, top: f32) -> Rect {
    Rect::from_min_max(pos2(left, top), pos2(left + SIDE, top + SIDE))
}

#[test]
fn the_button_is_twenty_points_at_every_seat() {
    for x in 0..3 {
        for y in 0..3 {
            assert_eq!((at(x, y).width(), at(x, y).height()), (20.0, 20.0), "XJustify {x}, YJustify {y}");
        }
    }
}

#[test]
fn left_and_top_puts_the_button_left_of_the_point_and_above_it() {
    assert_eq!(at(0, 0), square(80.0, 80.0));
}

#[test]
fn centre_and_top_puts_the_middle_across_the_point_and_the_button_above_it() {
    assert_eq!(at(1, 0), square(90.0, 80.0));
}

#[test]
fn right_and_top_puts_the_button_right_of_the_point_and_above_it() {
    assert_eq!(at(2, 0), square(100.0, 80.0));
}

#[test]
fn left_and_middle_puts_the_right_edge_at_the_point_and_the_middle_beside_it() {
    assert_eq!(at(0, 1), square(80.0, 90.0));
}

#[test]
fn centre_and_middle_puts_the_button_over_the_point() {
    assert_eq!(at(1, 1), square(90.0, 90.0));
}

#[test]
fn right_and_middle_puts_the_left_edge_at_the_point_and_the_middle_beside_it() {
    assert_eq!(at(2, 1), square(100.0, 90.0));
}

#[test]
fn left_and_bottom_puts_the_button_left_of_the_point_and_below_it() {
    assert_eq!(at(0, 2), square(80.0, 100.0));
}

#[test]
fn centre_and_bottom_puts_the_middle_across_the_point_and_the_button_below_it() {
    assert_eq!(at(1, 2), square(90.0, 100.0));
}

#[test]
fn right_and_bottom_puts_the_button_right_of_the_point_and_below_it() {
    assert_eq!(at(2, 2), square(100.0, 100.0));
}

#[test]
fn a_value_outside_the_three_is_left_or_top() {
    assert_eq!(at(7, 9), at(0, 0));
}

#[test]
fn a_pages_tag_stands_on_the_paper_or_one_papers_length_beside_it() {
    let size = (8.0, 4.0);
    for at in [(0.0, 0.0), (8.0, 4.0), (-8.0, -4.0), (16.0, 8.0), (4.0, 2.0)] {
        assert!(has_place(at, size), "{at:?}");
    }
    for at in [(-8.1, 0.0), (16.1, 0.0), (0.0, -4.1), (0.0, 8.1), (1.0e30, 0.0)] {
        assert!(!has_place(at, size), "{at:?}");
    }
}

#[test]
fn a_place_that_is_not_finite_is_no_place() {
    let size = (8.0, 4.0);
    for at in [(f64::NAN, 0.0), (0.0, f64::INFINITY), (f64::NEG_INFINITY, 0.0)] {
        assert!(!has_place(at, size), "{at:?}");
    }
    assert!(!has_place((0.0, 0.0), (f64::NAN, 4.0)));
}

#[test]
fn a_button_that_lies_on_another_moves_aside_by_whole_buttons() {
    let first = square(80.0, 80.0);
    assert_eq!(clear_of(first, &[]), first);
    assert_eq!(clear_of(first, &[first]), square(100.0, 80.0), "beside the one it lay on");
    assert_eq!(clear_of(first, &[first, square(100.0, 80.0)]), square(120.0, 80.0), "past both");
    assert_eq!(clear_of(first, &[square(71.0, 80.0)]), square(100.0, 80.0), "its middle lies inside the other");
    assert_eq!(clear_of(first, &[square(100.0, 80.0)]), first, "a button beside another stays");
}
