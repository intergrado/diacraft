use egui::{Pos2, Rect, pos2, vec2};

use super::place_among;

/// `count` tiles of 72 points in two columns, 6 points apart, from (10, 10).
fn grid(count: usize) -> Vec<Rect> {
    (0..count).map(|i| Rect::from_min_size(pos2(10.0 + (i % 2) as f32 * 78.0, 10.0 + (i / 2) as f32 * 78.0), vec2(72.0, 72.0))).collect()
}

fn place(tiles: &[Rect], x: f32, y: f32) -> usize {
    place_among(tiles, pos2(x, y))
}

#[test]
fn with_no_tiles_the_place_is_the_start() {
    assert_eq!(place(&[], 0.0, 0.0), 0);
}

#[test]
fn the_left_half_of_a_tile_is_before_it_and_the_right_half_after_it() {
    let one = grid(1);
    assert_eq!((place(&one, 20.0, 40.0), place(&one, 60.0, 40.0)), (0, 1));
}

#[test]
fn past_the_end_of_a_row_is_before_the_next_rows_first_tile() {
    let full = grid(4);
    assert_eq!(place(&full, 140.0, 40.0), 2);
    assert_eq!(place(&full, 20.0, 120.0), 2);
    assert_eq!(place(&full, 140.0, 120.0), 4);
    let half = grid(3);
    assert_eq!((place(&half, 20.0, 120.0), place(&half, 100.0, 120.0)), (2, 3));
}

#[test]
fn a_pointer_outside_on_each_side_gives_a_place_from_none_to_all() {
    let tiles = grid(4);
    assert_eq!(place(&tiles, -100.0, 40.0), 0, "left of the first row");
    assert_eq!(place(&tiles, -100.0, 120.0), 2, "left of the second row");
    assert_eq!(place(&tiles, 500.0, 40.0), 2, "right of the first row");
    assert_eq!(place(&tiles, 0.0, -500.0), 0, "above");
    assert_eq!(place(&tiles, 0.0, 500.0), 4, "below");
}

#[test]
fn the_gap_above_a_row_belongs_to_it() {
    assert_eq!(place(&grid(4), 20.0, 85.0), 2);
}

#[test]
fn a_rectangle_or_a_pointer_that_is_not_a_number_still_gives_a_place_among_the_tiles() {
    let odd = vec![Rect::from_min_size(Pos2::new(f32::NAN, f32::NAN), vec2(f32::NAN, f32::NAN)); 3];
    assert!(place(&odd, 10.0, 10.0) <= odd.len());
    let tiles = grid(3);
    for (x, y) in [(f32::NAN, 40.0), (20.0, f32::NAN), (f32::NAN, f32::NAN), (f32::INFINITY, f32::NEG_INFINITY)] {
        assert!(place(&tiles, x, y) <= tiles.len(), "({x}, {y})");
    }
}
