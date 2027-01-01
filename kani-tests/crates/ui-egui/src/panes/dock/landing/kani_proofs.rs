//! The side at which a pane docks whose title is held at a point (`side_at`).
//!
//! The first harness draws whole points up to 511 and counts the distances itself: with eighths of a point as far as 4,096, or any numbers, there was no answer in 300 seconds. That an area
//! or a point that is no number has no side is proved for all of them, and `a_pane_docks_at_the_nearest_edge_for_a_pointer_at_every_point` of the unit tests goes over every point of areas
//! of all sizes.
use egui::pos2;

use super::*;

/// `side_at` for **any** drawing area whose edges lie on whole points up to 511, one of no size and one turned inside out included, and **any** pointer there: a side only for a point 2 to 24 points
/// inside that edge and not past a quarter of the way to the edge across, and of several such edges the nearest; no side only where no edge is that near.
#[kani::proof]
#[kani::unwind(5)]
fn a_pane_docks_only_at_the_nearest_edge_that_the_pointer_is_just_inside() {
    let place = |x: i16, y: i16| pos2(f32::from(x), f32::from(y));
    let whole = || kani::any::<i16>() & 511;
    let (left, top, right, bottom) = (whole(), whole(), whole(), whole());
    let (x, y) = (whole(), whole());
    let found = side_at(Rect::from_min_max(place(left, top), place(right, bottom)), place(x, y));
    let far = |from: i16, to: i16| i32::from(to) - i32::from(from);
    // By `Side::index`: how many points inside the edge the pointer is, and how far the edge across is.
    let edges =
        [(far(left, x), far(left, right)), (far(x, right), far(left, right)), (far(top, y), far(top, bottom)), (far(y, bottom), far(top, bottom))];
    let inside = (left <= x) & (x <= right) & (top <= y) & (y <= bottom);
    let docks = |(depth, length): (i32, i32)| inside & (2 <= depth) & (depth <= 24) & (4 * depth <= length);
    match found {
        Some(side) => {
            let its = edges[side.index()];
            assert!(docks(its));
            for edge in edges {
                assert!(!docks(edge) | (its.0 <= edge.0));
            }
        }
        None => {
            for edge in edges {
                assert!(!docks(edge));
            }
        }
    }
    kani::cover!(found == Some(Side::Left), "the left edge");
    kani::cover!(found == Some(Side::Bottom), "the lower edge");
    kani::cover!(docks(edges[0]) & docks(edges[2]) & (found == Some(Side::Top)), "a corner nearer to the upper edge");
    kani::cover!(found.is_none() & inside & (edges[1].0 > 100), "the middle of a drawing");
}

/// `side_at` for an area or a pointer of which **any** one number is none, NaN or an infinity: no side.
#[kani::proof]
#[kani::unwind(5)]
fn a_pane_docks_nowhere_by_a_number_that_is_none() {
    let mut numbers = [0.0, 0.0, 800.0, 600.0, 10.0, 300.0];
    let odd: f32 = kani::any();
    kani::assume(!odd.is_finite());
    numbers[usize::from(kani::any::<u8>() % 6)] = odd;
    let area = Rect::from_min_max(pos2(numbers[0], numbers[1]), pos2(numbers[2], numbers[3]));
    assert!(side_at(area, pos2(numbers[4], numbers[5])).is_none());
    kani::cover!(odd.is_nan(), "no number");
    kani::cover!(odd == f32::INFINITY, "an area without end");
}
