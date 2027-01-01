//! What a target is handed for a picture shown smaller than its pixels: a smaller copy where it paints pixels, the picture itself where it writes it, and
//! the picture itself to a target of pixels where the picture is shown at its size, larger, or less than about 1.41 to 1.

use std::sync::Arc;

use diacraft_render::{Paint, Pixmap, Renderer, Target};
use diacraft_testkit::build::ShapeBuilder;
use kurbo::{Affine, BezPath, Point, Stroke};

use crate::painting::effects::three_d::{degrees, turned};
use crate::painting::picture::pictures::{foreign, picture, png_of};
use crate::support::meta_build::{dib_24, emf, stretch_dibits};
use crate::support::*;

/// A target of 4 by 4 inches at 100 to the inch that keeps every picture it is handed, with its place. It paints pixels or writes a file, as it is told.
struct Handed {
    pixels: bool,
    pictures: Vec<(Arc<Pixmap>, Affine)>,
    open: usize,
}

impl Handed {
    fn new(pixels: bool) -> Handed {
        Handed { pixels, pictures: Vec::new(), open: 0 }
    }

    /// The width and height of each picture handed over.
    fn sizes(&self) -> Vec<(u16, u16)> {
        self.pictures.iter().map(|(p, _)| (p.width(), p.height())).collect()
    }

    /// Where the corners of the first picture lie on paper.
    fn corners(&self) -> [Point; 2] {
        let (picture, place) = &self.pictures[0];
        [*place * Point::ZERO, *place * Point::new(f64::from(picture.width()), f64::from(picture.height()))]
    }
}

impl Target for Handed {
    fn to_px(&self) -> Affine {
        Affine::new([100.0, 0.0, 0.0, -100.0, 0.0, 400.0])
    }
    fn size(&self) -> (f64, f64) {
        (400.0, 400.0)
    }
    fn paints_pixels(&self) -> bool {
        self.pixels
    }
    fn shares_images(&self) -> bool {
        true
    }
    fn fill(&mut self, _: &BezPath, _: &Paint, _: bool) {}
    fn fill_with_paint_transform(&mut self, _: &BezPath, _: &Paint, _: bool, _: Affine) {}
    fn stroke_with_paint_transform(&mut self, _: &BezPath, _: &Stroke, _: &Paint, _: Affine) {}
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, _: &BezPath) {
        self.open += 1;
    }
    fn pop_clip(&mut self) {
        self.open = self.open.saturating_sub(1);
    }
    fn image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        self.pictures.push((Arc::clone(image), place));
    }
    fn mark(&self) -> usize {
        self.open
    }
    fn rewind(&mut self, mark: usize) {
        self.open = mark;
    }
}

/// A shape with a PNG of `w` by `h` gray pixels, 1 inch across and `tall` inches down.
fn shape_of(w: u32, h: u32, tall: f64) -> ShapeBuilder {
    let data = png_of(w, h, |x, y| if (x + y) % 5 == 0 { [0, 0, 0, 255] } else { [200, 200, 200, 255] });
    picture(0.5, 0.5, 1.0, tall, foreign("Bitmap", "image/png", data))
}

fn handed(renderer: &mut Renderer, shape: ShapeBuilder, pixels: bool) -> Handed {
    let mut target = Handed::new(pixels);
    renderer.draw_onto(&one_page(vec![shape]), 1, &mut target);
    target
}

#[test]
fn a_picture_at_its_size_or_a_little_smaller_is_handed_over_whole() {
    // Half, its own size, and 1.35, 1.4 and 1.41 to 1: every target gets the same picture at the same place.
    for side in [50, 100, 135, 140, 141] {
        let pixels = handed(&mut Renderer::new(), shape_of(side, side, 1.0), true);
        let written = handed(&mut Renderer::new(), shape_of(side, side, 1.0), false);
        assert_eq!(pixels.sizes(), [(side as u16, side as u16)]);
        assert_eq!(pixels.pictures[0].0.data_as_u8_slice(), written.pictures[0].0.data_as_u8_slice());
        assert_eq!(pixels.pictures[0].1, written.pictures[0].1);
    }
}

#[test]
fn a_shrunk_picture_is_handed_to_a_target_of_pixels_smaller_and_to_a_writer_whole() {
    let pixels = handed(&mut Renderer::new(), shape_of(390, 390, 1.0), true);
    let written = handed(&mut Renderer::new(), shape_of(390, 390, 1.0), false);
    assert_eq!(pixels.sizes(), [(138, 138)], "390, halved to 195, then by the square root of two to 138");
    assert_eq!(written.sizes(), [(390, 390)]);
    for (a, b) in pixels.corners().iter().zip(written.corners()) {
        assert!(a.distance(b) < 1.0e-9, "in the same box: {a:?} {b:?}");
    }
}

#[test]
fn each_way_of_a_picture_is_made_smaller_by_itself_and_an_odd_side_fills_the_same_box() {
    let squeezed = handed(&mut Renderer::new(), shape_of(390, 50, 0.5), true);
    assert_eq!(squeezed.sizes(), [(138, 50)], "3.9 to 1 across, 1 to 1 down");
    let odd = handed(&mut Renderer::new(), shape_of(645, 100, 1.0), true);
    let whole = handed(&mut Renderer::new(), shape_of(645, 100, 1.0), false);
    assert_eq!(odd.sizes(), [(115, 100)], "645, 323, 162, then 115 across; 1 to 1 down");
    for (a, b) in odd.corners().iter().zip(whole.corners()) {
        assert!(a.distance(b) < 1.0e-9, "in the same box: {a:?} {b:?}");
    }
}

#[test]
fn at_2_and_4_to_1_a_picture_is_halved_once_and_twice_and_between_steps_it_takes_the_step_below() {
    for (side, made) in [(142, 101), (200, 100), (201, 101), (282, 141), (283, 101), (400, 100)] {
        assert_eq!(handed(&mut Renderer::new(), shape_of(side, side, 1.0), true).sizes(), [(made, made)], "{side} pixels on 100");
    }
}

#[test]
fn a_smaller_picture_is_made_once_and_kept_for_the_next_frame() {
    let doc = one_page(vec![shape_of(390, 390, 1.0)]);
    let mut renderer = Renderer::new();
    let (mut first, mut second) = (Handed::new(true), Handed::new(true));
    renderer.draw_onto(&doc, 1, &mut first);
    renderer.draw_onto(&doc, 1, &mut second);
    assert!(Arc::ptr_eq(&first.pictures[0].0, &second.pictures[0].0));
}

#[test]
fn a_faded_picture_is_made_smaller_after_it_is_faded() {
    let faded = shape_of(390, 390, 1.0).cell("Transparency", "0.5");
    let pixels = handed(&mut Renderer::new(), faded, true);
    assert_eq!(pixels.sizes(), [(138, 138)]);
    let alpha = pixels.pictures[0].0.data_as_u8_slice()[3];
    assert!((i16::from(alpha) - 128).abs() <= 1, "{alpha}");
}

#[test]
fn a_bitmap_of_a_metafile_shown_small_is_handed_over_smaller() {
    let pixels: Vec<[u8; 3]> = (0..390 * 390).map(|i| if i % 7 == 0 { [0; 3] } else { [255; 3] }).collect();
    let records = [stretch_dibits([0, 0, 80, 40], &dib_24(390, 390, &pixels), 0x00CC_0020)];
    let shape = picture(0.5, 0.5, 1.0, 1.0, foreign("EnhMetaFile", "image/x-emf", emf(&records)));
    assert_eq!(handed(&mut Renderer::new(), shape.clone(), true).sizes(), [(138, 138)]);
    assert_eq!(handed(&mut Renderer::new(), shape, false).sizes(), [(390, 390)]);
}

#[test]
fn a_picture_on_a_face_in_perspective_is_painted_from_smaller_pictures() {
    // A picture of 800 pixels on a face of 100 pixels, turned 40 degrees and seen with an angle of view of 60: every cell is painted from a smaller copy.
    let data = png_of(800, 800, |x, y| if (x + y) % 9 == 0 { [0, 0, 0, 255] } else { [255, 0, 0, 255] });
    let shape = picture(1.5, 1.5, 1.0, 1.0, foreign("Image", "image/png", data)).cell("LocPinX", "0.5").cell("LocPinY", "0.5");
    let seen = turned(shape.cell("PinX", "2").cell("PinY", "2"), "2", 40.0, 0.0, 0.0).cell("Perspective", &degrees(60.0));
    let pixels = handed(&mut Renderer::new(), seen.clone(), true);
    let written = handed(&mut Renderer::new(), seen, false);
    assert!(pixels.pictures.len() > 1, "drawn in cells");
    assert!(pixels.sizes().iter().all(|&(w, h)| w <= 200 && h <= 200), "{:?}", pixels.sizes());
    assert!(written.sizes().iter().all(|&size| size == (800, 800)));
}
