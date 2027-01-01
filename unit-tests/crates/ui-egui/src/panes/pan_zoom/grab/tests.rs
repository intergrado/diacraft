use egui::{CursorIcon, Rect, pos2, vec2};

use super::*;

const REACH: f32 = 8.0;

fn thumb() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 150.0))
}

fn large() -> Rect {
    Rect::from_min_size(pos2(50.0, 30.0), vec2(80.0, 60.0))
}

fn small() -> Rect {
    Rect::from_min_size(pos2(100.0, 60.0), vec2(14.0, 11.0))
}

fn at(shown: Rect, x: f32, y: f32) -> Grab {
    Grab::at(shown, thumb(), pos2(x, y), REACH)
}

#[test]
fn a_side_is_taken_to_either_side_of_it_and_the_box_moves_by_its_inside() {
    let b = large();
    assert_eq!(at(b, 46.0, 60.0), Grab::Side(Side::Left, -4.0));
    assert_eq!(at(b, 55.0, 60.0), Grab::Side(Side::Left, 5.0));
    assert_eq!(at(b, 135.0, 60.0), Grab::Side(Side::Right, 5.0));
    assert_eq!(at(b, 90.0, 25.0), Grab::Side(Side::Top, -5.0));
    assert_eq!(at(b, 90.0, 94.0), Grab::Side(Side::Bottom, 4.0));
    assert_eq!(at(b, 90.0, 60.0), Grab::Move(vec2(0.0, 0.0)));
    assert_eq!(at(b, 100.0, 70.0), Grab::Move(vec2(10.0, 10.0)));
}

#[test]
fn a_corner_of_a_large_box_is_still_a_corner_and_a_side_ends_there() {
    let b = large();
    for p in [b.left_top(), b.right_top(), b.right_bottom(), b.left_bottom()] {
        assert_eq!(Grab::at(b, thumb(), p, REACH), Grab::Corner, "{p:?}");
    }
    assert_eq!(at(b, 53.0, 33.0), Grab::Corner, "inside, near the corner");
    assert_eq!(at(b, 46.0, 34.0), Grab::Corner, "outside, near the corner");
    assert_eq!(at(b, 44.0, 50.0), Grab::Side(Side::Left, -6.0), "further along, the side");
}

#[test]
fn a_drag_beside_a_box_that_shows_draws_a_new_one_and_a_click_there_centres() {
    assert_eq!(at(large(), 180.0, 120.0), Grab::Draw(pos2(180.0, 120.0)));
    assert!(at(large(), 180.0, 120.0).takes_click());
    assert!(!at(large(), 46.0, 60.0).takes_click(), "a click on a side does nothing");
}

#[test]
fn the_middle_of_a_small_box_moves_it_and_the_middles_of_its_sides_keep_from_its_corners() {
    let b = small();
    let middle = b.center();
    assert_eq!(Grab::at(b, thumb(), middle, REACH), Grab::Move(vec2(0.0, 0.0)));
    assert_eq!(Grab::at(b, thumb(), b.right_center() + vec2(5.0, 0.0), REACH), Grab::Side(Side::Right, 5.0));
    assert_eq!(Grab::at(b, thumb(), b.center_top() - vec2(0.0, 5.0), REACH), Grab::Side(Side::Top, -5.0));
    assert_eq!(Grab::at(b, thumb(), b.right_bottom(), REACH), Grab::Corner);
}

#[test]
fn where_no_side_shows_a_drag_draws_a_box() {
    let off = Rect::from_min_size(pos2(500.0, 30.0), vec2(80.0, 60.0));
    let around = Rect::from_min_size(pos2(-50.0, -50.0), vec2(400.0, 300.0));
    let flush = thumb();
    for p in [pos2(10.0, 10.0), pos2(100.0, 70.0)] {
        assert_eq!(Grab::at(off, thumb(), p, REACH), Grab::Draw(p), "wholly off the picture");
        assert_eq!(Grab::at(around, thumb(), p, REACH), Grab::Draw(p), "larger than the picture on every side");
    }
    assert_ne!(Grab::at(flush, thumb(), pos2(100.0, 70.0), REACH), Grab::Draw(pos2(100.0, 70.0)), "a box as large as the picture shows");
}

#[test]
fn a_box_partly_off_the_picture_is_held_by_what_shows() {
    let partly = Rect::from_min_size(pos2(150.0, 30.0), vec2(80.0, 60.0));
    assert_eq!(Grab::at(partly, thumb(), pos2(148.0, 60.0), REACH), Grab::Side(Side::Left, -2.0));
}

#[test]
fn the_pointer_says_what_a_press_would_take() {
    let b = large();
    let icon = |x: f32, y: f32| at(b, x, y).cursor();
    assert_eq!(icon(46.0, 60.0), CursorIcon::ResizeHorizontal);
    assert_eq!(icon(90.0, 94.0), CursorIcon::ResizeVertical);
    assert_eq!(icon(130.0, 90.0), CursorIcon::ResizeNwSe);
    assert_eq!(icon(90.0, 60.0), CursorIcon::Grab);
    assert_eq!(icon(180.0, 120.0), CursorIcon::Crosshair);
    let around = Rect::from_min_size(pos2(-50.0, -50.0), vec2(400.0, 300.0));
    assert_eq!(Grab::at(around, thumb(), pos2(5.0, 5.0), REACH).cursor(), CursorIcon::Crosshair);
}
