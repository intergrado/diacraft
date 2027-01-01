//! Which cells take a line and what is left of the lines.

mod any_grid;

use super::{Axis, Piece, plan};

const LEAST: [f64; 2] = [0.01, 0.01];

fn across(at: f64, from: f64, to: f64) -> Piece {
    Piece { axis: Axis::Across, at, from, to }
}

fn down(at: f64, from: f64, to: f64) -> Piece {
    Piece { axis: Axis::Down, at, from, to }
}

/// The sides of the box from `(left, bottom)` to `(right, top)`.
fn cell(left: f64, bottom: f64, right: f64, top: f64) -> [Piece; 4] {
    [across(bottom, left, right), across(top, left, right), down(left, bottom, top), down(right, bottom, top)]
}

/// The strokes round the two halves of a box, each reaching a little past its corners.
fn frame_of_both(reach: f64) -> Vec<Piece> {
    vec![
        across(0.0, -reach, 1.0 + reach),
        across(1.0, -reach, 1.0 + reach),
        down(0.0, -reach, 1.0 + reach),
        down(0.5, -reach, 1.0 + reach),
        down(1.0, -reach, 1.0 + reach),
    ]
}

#[test]
fn a_cell_whose_sides_one_look_covers_takes_it_and_nothing_is_left() {
    let cells = [cell(0.0, 0.0, 0.5, 1.0), cell(0.5, 0.0, 1.0, 1.0)];
    let strokes = frame_of_both(0.005);
    let plan = plan(&cells, &[&strokes], LEAST);
    assert_eq!(plan.taken, [Some(0), Some(0)]);
    assert_eq!(plan.left, [Some(Vec::new())]);
}

#[test]
fn the_stretch_beside_a_cell_that_takes_nothing_stays() {
    let cells = [cell(0.0, 0.0, 0.5, 1.0), cell(0.5, 0.0, 1.0, 1.0)];
    // The right cell has no line on its right side.
    let strokes = frame_of_both(0.005).into_iter().filter(|s| !(s.axis == Axis::Down && s.at == 1.0)).collect::<Vec<_>>();
    let plan = plan(&cells, &[&strokes], LEAST);
    assert_eq!(plan.taken, [Some(0), None]);
    // The edge between the two is drawn for the right cell, and the top and bottom lines go on over it.
    let left = plan.left[0].clone().expect("cut");
    assert_eq!(left, [across(0.0, 0.5, 1.005), across(1.0, 0.5, 1.005), down(0.5, -0.005, 1.005)]);
}

#[test]
fn a_cell_merged_over_two_columns_takes_the_look_of_one_long_stroke() {
    let cells = [cell(0.0, 0.0, 1.0, 1.0)];
    let strokes = frame_of_both(0.005).into_iter().filter(|s| s.at != 0.5).collect::<Vec<_>>();
    let plan = plan(&cells, &[&strokes], LEAST);
    assert_eq!(plan.taken, [Some(0)]);
    assert_eq!(plan.left, [Some(Vec::new())]);
}

#[test]
fn a_side_of_another_look_keeps_the_cell_without_a_line_and_both_looks_whole() {
    let cells = [cell(0.0, 0.0, 1.0, 1.0)];
    let three = [across(0.0, 0.0, 1.0), across(1.0, 0.0, 1.0), down(0.0, 0.0, 1.0)];
    let one = [down(1.0, 0.0, 1.0)];
    let plan = plan(&cells, &[&three, &one], LEAST);
    assert_eq!(plan.taken, [None]);
    assert_eq!(plan.left, [None, None]);
}

#[test]
fn a_stroke_off_the_grid_line_holds_no_side() {
    let cells = [cell(0.0, 0.0, 1.0, 1.0)];
    let strokes = [across(0.01, 0.0, 1.0), across(0.99, 0.0, 1.0), down(0.01, 0.0, 1.0), down(0.99, 0.0, 1.0)];
    let plan = plan(&cells, &[&strokes], LEAST);
    assert_eq!(plan.taken, [None]);
    assert_eq!(plan.left, [None]);
}

#[test]
fn strokes_that_lie_over_each_other_leave_no_more_than_one_of_them_would() {
    // A file can hold one stroke any number of times: what is left is cut from the stretch once, and does not grow with the copies.
    let cells = [cell(0.0, 0.0, 0.5, 1.0), cell(0.5, 0.0, 1.0, 1.0)];
    let once: Vec<Piece> = frame_of_both(0.005).into_iter().filter(|s| !(s.axis == Axis::Down && s.at == 1.0)).collect();
    let over: Vec<Piece> = once.iter().flat_map(|&stroke| [stroke; 100]).collect();
    assert_eq!(plan(&cells, &[&over], LEAST).left, plan(&cells, &[&once], LEAST).left);
}
