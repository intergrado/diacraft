use egui::{Rect, pos2, vec2};

use super::*;

fn window() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))
}

/// A pane `width` wide with its left side at `left`, under the ribbon and over the status bar.
fn pane(left: f32, width: f32) -> Rect {
    Rect::from_min_size(pos2(left, 150.0), vec2(width, 620.0))
}

/// The room of the whole height of the window from `left` to `right`.
fn room(left: f32, right: f32) -> Rect {
    Rect::from_x_y_ranges(left..=right, window().y_range())
}

#[test]
fn a_pane_at_the_right_leaves_the_room_at_its_left() {
    assert_eq!(room_beside(window(), pane(1000.0, 280.0)), room(0.0, 1000.0));
}

#[test]
fn a_pane_at_the_left_leaves_the_room_at_its_right() {
    assert_eq!(room_beside(window(), pane(0.0, 300.0)), room(300.0, 1280.0));
}

#[test]
fn a_pane_in_the_middle_leaves_the_wider_side() {
    assert_eq!(room_beside(window(), pane(300.0, 280.0)), room(580.0, 1280.0));
    assert_eq!(room_beside(window(), pane(700.0, 280.0)), room(0.0, 700.0));
}

#[test]
fn a_side_under_420_points_wide_leaves_the_whole_window() {
    assert_eq!(room_beside(window(), pane(419.0, 861.0)), window());
    assert_eq!(room_beside(window(), pane(420.0, 860.0)), room(0.0, 420.0));
    // Two sides too narrow for a dialog, though 800 points together.
    assert_eq!(room_beside(window(), pane(400.0, 480.0)), window());
}

#[test]
fn a_pane_that_runs_over_the_window_leaves_no_side_of_it() {
    assert_eq!(room_beside(window(), pane(-100.0, 1500.0)), window());
}
