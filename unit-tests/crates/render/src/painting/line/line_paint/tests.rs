//! The rectangles of a line's gradient are cut to what is painted: simple outlines, so a clip by the odd-crossings rule leaves no hole, and
//! a piece past the limits of the union painted in one colour.

use std::cell::Cell;

use diacraft_color::Rgba;
use kurbo::{Affine, BezPath, Rect, Shape as _, Stroke};

use super::*;
use crate::frames::limits::WORK_PER_SILHOUETTE_ELEMENT;
use crate::painting::canvas::Canvas;

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

/// A 10 by 10 inch page at 10 pixels to the inch.
fn canvas() -> Canvas {
    Canvas::new(100, 100, Affine::new([10.0, 0.0, 0.0, -10.0, 0.0, 100.0]))
}

/// A blue square over the whole page with a red one in its middle half.
fn two_rectangles() -> LinePaint {
    let rects = vec![(Rect::new(0.0, 0.0, 1.0, 1.0), Rgba::rgb(0, 0, 255)), (Rect::new(0.25, 0.25, 0.75, 0.75), Rgba::rgb(255, 0, 0))];
    LinePaint::Bands(Bands { rects, unit_to_paper: Affine::scale(10.0), tolerance: 0.001, flat: Cell::new(false) })
}

/// The pixel at (`x`, `y`) paper inches, premultiplied.
fn at(pixels: &[u8], x: usize, y: usize) -> [u8; 4] {
    let i = ((100 - y - 1) * 100 + x) * 4;
    [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
}

fn painted_pixel(draw: impl FnOnce(&mut Canvas), x: usize, y: usize) -> [u8; 4] {
    let mut canvas = canvas();
    draw(&mut canvas);
    at(&canvas.finish(), x * 10, y * 10)
}

#[test]
fn a_line_that_crosses_itself_has_no_hole_at_the_crossing() {
    let mut cross = BezPath::new();
    cross.move_to((2.0, 2.0));
    cross.line_to((8.0, 8.0));
    cross.move_to((2.0, 8.0));
    cross.line_to((8.0, 2.0));
    let paint = two_rectangles();
    assert_eq!(painted_pixel(|c| paint.stroke(c, &cross, &Stroke::new(1.0)), 5, 5), RED, "the middle of the crossing");
    assert_eq!(painted_pixel(|c| paint.stroke(c, &cross, &Stroke::new(1.0)), 2, 2), BLUE, "an end, outside the inner rectangle");
    assert!(!paint.fell_flat());
}

#[test]
fn a_mark_filled_by_the_winding_rule_over_itself_has_no_hole() {
    let mut two = Rect::new(3.0, 3.0, 6.0, 6.0).to_path(0.1);
    two.extend(Rect::new(4.0, 4.0, 7.0, 7.0).to_path(0.1).iter());
    let paint = two_rectangles();
    assert_eq!(painted_pixel(|c| paint.fill(c, &two, false), 5, 5), RED, "where the two squares lie over each other");
    assert!(!paint.fell_flat());
}

#[test]
fn an_outline_past_the_limits_is_painted_in_the_outermost_colour_and_says_so() {
    let mut zigzag = BezPath::new();
    zigzag.move_to((1.0, 5.0));
    for i in 1..12_000_u32 {
        zigzag.line_to((1.0 + f64::from(i) * 0.0006, if i % 2 == 0 { 5.0 } else { 5.01 }));
    }
    let paint = two_rectangles();
    assert_eq!(painted_pixel(|c| paint.stroke(c, &zigzag, &Stroke::new(0.5)), 5, 5), BLUE);
    assert!(paint.fell_flat());
}

#[test]
fn the_work_of_a_rectangular_gradient_grows_with_the_pieces_of_path_and_the_dashes() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((1.0, 1.0));
    let paint = two_rectangles();
    let plain = paint.work(&path, 0, 1, None);
    assert!(paint.work(&path, 1_000, 1, None) >= plain + 2_000 * WORK_PER_SILHOUETTE_ELEMENT);
    path.line_to((2.0, 2.0));
    assert!(paint.work(&path, 0, 1, None) > plain);
    assert_eq!(LinePaint::solid(Rgba::rgb(0, 0, 0)).work(&path, 1_000, 1, None), 0, "a plain colour costs no more");
}
