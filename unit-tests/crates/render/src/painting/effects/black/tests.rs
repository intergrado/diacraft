use diacraft_color::Rgba;
use kurbo::{Point, Shape as _};

use super::*;
use crate::painting::canvas::Canvas;
use crate::painting::target::GradientKind;

const RED: Rgba = Rgba::rgb(255, 0, 0);

/// The stops a gradient of `stops` has in black and white: where each stands and its red (its green and blue are the same) and alpha.
fn turned(stops: &[(f64, Rgba)]) -> Vec<(f64, u8, u8)> {
    let kind = GradientKind::Linear { start: Point::new(0.0, 0.0), end: Point::new(1.0, 0.0) };
    let stops = stops.iter().map(|&(offset, color)| GradientStop { offset, color }).collect();
    let Paint::Gradient(made) = black_paint(&Paint::Gradient(Gradient { kind, stops })) else { panic!("a gradient stays one") };
    assert_eq!(made.kind, kind);
    made.stops
        .iter()
        .map(|stop| {
            assert_eq!([stop.color.r; 2], [stop.color.g, stop.color.b]);
            (stop.offset, stop.color.r, stop.color.a)
        })
        .collect()
}

#[test]
fn a_colour_that_is_not_white_is_black_and_keeps_its_alpha() {
    assert_eq!(black_paint(&Paint::Solid(Rgba::rgba(255, 255, 0, 128))), Paint::Solid(Rgba::rgba(0, 0, 0, 128)));
    assert_eq!(black_paint(&Paint::Solid(Rgba::rgb(254, 255, 255))), Paint::Solid(Rgba::BLACK));
    assert_eq!(black_paint(&Paint::Solid(Rgba::rgba(255, 255, 255, 40))), Paint::Solid(Rgba::rgba(255, 255, 255, 40)));
}

#[test]
fn a_gradient_with_no_white_is_black_throughout() {
    assert_eq!(turned(&[(0.0, RED), (0.7, Rgba::rgba(0, 255, 0, 10)), (1.0, RED)]), [(0.0, 0, 255), (0.7, 0, 10), (1.0, 0, 255)]);
}

#[test]
fn a_gradient_is_white_only_between_two_white_stops() {
    let made = turned(&[(0.0, RED), (0.4, Rgba::WHITE), (0.6, Rgba::WHITE), (1.0, RED)]);
    assert_eq!(made, [(0.0, 0, 255), (0.4, 0, 255), (0.4, 255, 255), (0.6, 255, 255), (0.6, 0, 255), (1.0, 0, 255)]);
    assert_eq!(turned(&[(0.0, RED), (0.5, Rgba::WHITE), (1.0, RED)]), [(0.0, 0, 255), (0.5, 0, 255), (1.0, 0, 255)]);
}

#[test]
fn a_gradient_that_ends_in_white_is_white_beyond_that_end() {
    let made = turned(&[(0.0, RED), (1.0, Rgba::WHITE)]);
    assert_eq!(made, [(0.0, 0, 255), (1.0 - WHITE_END, 0, 255), (1.0 - WHITE_END, 255, 255), (1.0, 255, 255)]);
    let made = turned(&[(0.0, Rgba::WHITE), (1.0, RED)]);
    assert_eq!(made, [(0.0, 255, 255), (WHITE_END, 255, 255), (WHITE_END, 0, 255), (1.0, 0, 255)]);
}

#[test]
fn the_change_inside_an_end_never_passes_the_next_stop() {
    let close = WHITE_END / 4.0;
    let made = turned(&[(0.0, Rgba::WHITE), (close, RED), (1.0, RED)]);
    assert_eq!(made, [(0.0, 255, 255), (close / 2.0, 255, 255), (close / 2.0, 0, 255), (close, 0, 255), (1.0, 0, 255)]);
    assert_eq!(turned(&[]), []);
}

#[test]
fn a_pixel_is_white_when_its_colours_are_its_alpha() {
    let mut pixels = [255, 255, 255, 255, 90, 90, 90, 90, 90, 90, 89, 90, 0, 0, 0, 0, 200, 0, 0, 200, 7];
    black_pixels(&mut pixels);
    assert_eq!(pixels, [255, 255, 255, 255, 90, 90, 90, 90, 0, 0, 0, 90, 0, 0, 0, 0, 0, 0, 0, 200, 7]);
}

#[test]
fn a_picture_is_turned_and_the_original_is_left_alone() {
    let mut image = Pixmap::new(2, 1);
    image.data_as_u8_slice_mut().copy_from_slice(&[200, 0, 0, 200, 100, 100, 100, 100]);
    let made = black_pixmap(&image);
    assert_eq!(made.data_as_u8_slice(), &[0, 0, 0, 200, 100, 100, 100, 100]);
    assert_eq!(image.data_as_u8_slice(), &[200, 0, 0, 200, 100, 100, 100, 100]);
    assert_eq!((made.width(), made.height()), (2, 1));
}
/// A cell covering the first pixel of a one-pixel picture.
fn one_cell() -> ImageCell {
    ImageCell { part: Rect::new(0.0, 0.0, 1.0, 1.0), cut: Rect::new(0.0, 0.0, 1.0, 1.0).to_path(0.1), place: Affine::IDENTITY }
}

#[test]
fn a_picture_in_a_mask_is_passed_on_as_it_is_and_its_content_is_turned_black() {
    let mut canvas = Canvas::new(2, 2, Affine::IDENTITY);
    let picture = |rgba: [u8; 4]| {
        let mut image = Pixmap::new(1, 1);
        image.data_as_u8_slice_mut().copy_from_slice(&rgba);
        Arc::new(image)
    };
    let (grey, colour, cells) = (picture([128, 128, 128, 255]), picture([0, 0, 255, 255]), [one_cell()]);
    let layer = Layer { area: Rect::new(0.0, 0.0, 2.0, 2.0), reach: 0.0, outside: false, opacity: 1.0 };
    let mut blacked = Blacked::new(&mut canvas);
    blacked.push_mask(&layer);
    blacked.image_cells(&grey, &cells);
    blacked.mask_content();
    blacked.image_cells(&colour, &cells);
    blacked.pop_mask();
    let pixels = canvas.finish();
    assert_eq!(&pixels[..4], &[0, 0, 0, 128], "black at half alpha through the mask");
}
