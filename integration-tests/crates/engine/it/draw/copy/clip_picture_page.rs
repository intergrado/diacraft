//! The picture of a copy with nothing selected: the box round the shapes of the page and of the backgrounds it shows, on white paper, at the
//! pixels to the inch of the screen the window stands on. The pictures are read back by parsers that know nothing of the writers.

use std::io::Cursor;

use diacraft_engine::draw::{ClipboardPicture, PictureError, shape_corners, units_per_inch};
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::draw::copy::clip_picture::{Image, budget, bundled, page_fixture, picture, readback, rectangle, svg_root, svg_size, words_of};
use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, run};

const WHITE: [u8; 4] = [255, 255, 255, 255];

/// The picture of a copy of the session's page with nothing selected.
fn copied(s: &mut Session) -> ClipboardPicture {
    run(s, "edit.copy", json!({}));
    picture(s)
}

fn png(picture: &ClipboardPicture) -> Image {
    Image::of(&picture.png(&budget()).unwrap())
}

/// The pixels to the metre the PNG says it has, both ways.
fn per_metre(picture: &ClipboardPicture) -> (u32, u32) {
    let bytes = picture.png(&budget()).unwrap();
    let reader = png::Decoder::new(Cursor::new(&bytes[..])).read_info().expect("a PNG");
    let dims = reader.info().pixel_dims.expect("its density");
    (dims.xppu, dims.yppu)
}

/// The frame of the EMF of the copy, right and bottom, in hundredths of a millimetre.
fn emf_frame(picture: &ClipboardPicture) -> [f64; 2] {
    let emf = picture.emf(&budget()).unwrap();
    let word = |at: usize| f64::from(i32::from_le_bytes(emf[at..at + 4].try_into().unwrap()));
    [word(32), word(36)]
}

/// Whether `pixels` is the box of `inches` at 96 to the inch with its margin of a pixel and the room of a line's half width.
fn close(pixels: u32, inches: f64) -> bool {
    let wanted = inches * 96.0 + 2.0;
    (f64::from(pixels) - wanted).abs() <= 2.0
}

fn sized(image: &Image, width: f64, height: f64) -> bool {
    close(image.width, width) && close(image.height, height)
}

#[test]
fn a_copy_with_nothing_selected_is_the_box_of_the_shapes_on_white() {
    bundled();
    let mut s = blank_session();
    rectangle(&mut s, 2.0, 2.0, 2.0, 1.0, "");
    let picture = copied(&mut s);
    assert!(!picture.is_whole_page(), "not the page on its paper");
    let image = png(&picture);
    assert!(sized(&image, 2.0, 1.0), "{} by {}", image.width, image.height);
    assert_eq!(image.pixel(0, 0), WHITE, "white behind the shapes");
    // The SVG, the PDF and the EMF cover the same box.
    let (width, height) = (f64::from(image.width), f64::from(image.height));
    assert_eq!(svg_size(&svg_root(&picture.svg(&budget()).unwrap())), (width, height));
    let pdf = readback::read(&picture.pdf(&budget()).unwrap());
    assert!((pdf.size.0 - width * 0.75).abs() < 0.01 && (pdf.size.1 - height * 0.75).abs() < 0.01, "{:?}", pdf.size);
    let frame = emf_frame(&picture);
    assert!((frame[0] - width * 2540.0 / 96.0).abs() <= 1.0 && (frame[1] - height * 2540.0 / 96.0).abs() <= 1.0, "{frame:?}");
    // Copy Page as Picture stays the whole page.
    let whole = png(&s.page_picture(1).unwrap());
    assert_eq!((whole.width, whole.height), (1056, 816));
}

#[test]
fn a_copy_of_the_page_is_the_box_of_its_shapes_with_its_background_s_on_white() {
    bundled();
    let mut s = blank_session();
    let one = rectangle(&mut s, 1.0, 5.0, 1.0, 1.0, "Alpha");
    run(&mut s, "shape.format", json!({"ids": [one], "fill": "#FF0000"}));
    let background = id_of(&run(&mut s, "page.add", json!({"background": true})));
    let behind = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": background, "x": 4.0, "y": 2.0})));
    run(&mut s, "shape.format", json!({"ids": [behind], "page": background, "fill": "#0000FF"}));
    run(&mut s, "shape.set_text", json!({"id": behind, "page": background, "text": "Behind"}));
    run(&mut s, "page.background", json!({"page": 1, "background": background}));
    run(&mut s, "edit.copy", json!({"page": 1}));
    let picture = picture(&s);
    assert!(!picture.is_whole_page());
    // The rectangle at (1, 5) and the background's at (4, 2), each where it is, and no paper beyond them.
    let (left, bottom, right, top) = picture.area(&budget()).unwrap();
    assert!((left - 1.0).abs() < 0.05 && (top - 6.0).abs() < 0.05, "{left} {bottom} {right} {top}");
    assert!(bottom > 1.0 && bottom < 2.0 && right > 4.0 && right < 5.0, "{left} {bottom} {right} {top}");
    let image = png(&picture);
    let (width, height) = (f64::from(image.width), f64::from(image.height));
    assert!((width - (right - left) * 96.0).abs() < 1.0e-6 && (height - (top - bottom) * 96.0).abs() < 1.0e-6, "{width} by {height}");
    assert_eq!(image.pixel(0, 0), WHITE, "white behind the shapes");
    assert!(image.has([255, 0, 0]) && image.has([0, 0, 255]), "the page and its background");
    let root = svg_root(&picture.svg(&budget()).unwrap());
    assert_eq!(svg_size(&root), (width, height));
    assert!(words_of(&root).contains("Alpha") && words_of(&root).contains("Behind"));
    let pdf = readback::read(&picture.pdf(&budget()).unwrap());
    assert!((pdf.size.0 - width * 0.75).abs() < 0.01 && (pdf.size.1 - height * 0.75).abs() < 0.01, "{:?}", pdf.size);
}

#[test]
fn the_box_holds_the_shapes_of_the_background_page() {
    bundled();
    // A rectangle (2,2)-(4,3) on the page and a 1 in square at the lower left of its background page.
    let (mut s, _, _) = page_fixture();
    let picture = copied(&mut s);
    let image = png(&picture);
    assert!(sized(&image, 4.0, 3.0), "{} by {}", image.width, image.height);
    assert!(image.has([255, 0, 0]) && image.has([0, 0, 255]), "the page and its background");
    let (left, bottom, right, top) = picture.area(&budget()).unwrap();
    assert!(left.abs() < 0.05 && bottom.abs() < 0.05 && (right - 4.0).abs() < 0.05 && (top - 3.0).abs() < 0.05, "{left} {bottom} {right} {top}");
}

#[test]
fn a_guide_far_away_changes_nothing() {
    bundled();
    let mut s = blank_session();
    rectangle(&mut s, 2.0, 2.0, 2.0, 1.0, "");
    let plain = png(&copied(&mut s));
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 10.5}));
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 7.5}));
    let guided = png(&copied(&mut s));
    assert_eq!((guided.width, guided.height), (plain.width, plain.height));
    assert!(sized(&guided, 2.0, 1.0), "{} by {}", guided.width, guided.height);
}

#[test]
fn white_is_behind_a_shape_that_hangs_off_the_paper() {
    bundled();
    let mut s = blank_session();
    rectangle(&mut s, -1.0, -0.5, 2.0, 1.0, "");
    let image = png(&copied(&mut s));
    assert!(sized(&image, 2.0, 1.0), "{} by {}", image.width, image.height);
    assert!(image.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255), "no pixel of the box is see-through");
    assert_eq!(image.pixel(0, 0), WHITE);
}

#[test]
fn a_page_with_a_background_alone_cannot_be_copied() {
    bundled();
    let (mut s, rect, _) = page_fixture();
    run(&mut s, "shape.delete", json!({"ids": [rect]}));
    let refused = s.execute("edit.copy", &json!({}));
    assert!(matches!(&refused, Err(EngineError::Failed { msg, .. }) if msg.contains("no shapes")), "{refused:?}");
    assert!(s.clipboard().is_none());
}

#[test]
fn a_big_page_with_a_small_shape_has_its_bitmap() {
    bundled();
    let mut s = blank_session();
    rectangle(&mut s, 2.0, 2.0, 2.0, 1.0, "");
    run(&mut s, "page.size", json!({"page": 1, "width": 200.0, "height": 100.0}));
    let picture = copied(&mut s);
    assert!(picture.check_raster().is_ok(), "{:?}", picture.check_raster());
    let image = png(&picture);
    assert!(sized(&image, 2.0, 1.0), "{} by {}", image.width, image.height);
}

#[test]
fn shapes_far_apart_on_a_big_page_have_no_bitmap_but_the_svg() {
    bundled();
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"page": 1, "width": 200.0, "height": 100.0}));
    rectangle(&mut s, 1.0, 1.0, 1.0, 1.0, "");
    rectangle(&mut s, 198.0, 98.0, 1.0, 1.0, "");
    let picture = copied(&mut s);
    let refused = picture.check_raster();
    assert!(matches!(&refused, Err(PictureError::TooLarge(why)) if why.contains("pixels")), "{refused:?}");
    assert!(matches!(picture.png(&budget()), Err(PictureError::TooLarge(_))));
    let (width, height) = svg_size(&svg_root(&picture.svg(&budget()).unwrap()));
    assert!(width > 18_800.0 && width < 19_200.0 && height > 9_200.0 && height < 9_600.0, "{width} by {height}");
}

#[test]
fn a_shape_on_a_hidden_layer_does_not_widen_the_box_or_refuse_the_bitmap() {
    bundled();
    let mut s = blank_session();
    rectangle(&mut s, 2.0, 2.0, 2.0, 1.0, "");
    let far = rectangle(&mut s, 400.0, 2.0, 1.0, 1.0, "");
    run(&mut s, "layer.add", json!({"name": "Away"}));
    run(&mut s, "layer.assign", json!({"ids": [far], "layers": ["Away"]}));
    run(&mut s, "layer.set", json!({"layer": "Away", "visible": false}));
    let picture = copied(&mut s);
    assert!(picture.check_raster().is_ok(), "{:?}", picture.check_raster());
    let image = png(&picture);
    assert!(sized(&image, 2.0, 1.0), "{} by {}", image.width, image.height);
}

#[test]
fn at_192_to_the_inch_the_bitmap_is_twice_the_pixels_and_the_vector_pictures_are_the_same_size() {
    bundled();
    let mut s = blank_session();
    rectangle(&mut s, 2.0, 2.0, 2.0, 1.0, "");
    let at_96 = copied(&mut s);
    let small = png(&at_96);
    let dense = at_96.at_density(192.0);
    let big = png(&dense);
    assert_eq!((big.width, big.height), (2 * small.width, 2 * small.height));
    assert_eq!(per_metre(&at_96), (3780, 3780));
    assert_eq!(per_metre(&dense), (7559, 7559));
    let size = |p: &ClipboardPicture| svg_size(&svg_root(&p.svg(&budget()).unwrap()));
    assert_eq!(size(&dense), size(&at_96));
    assert_eq!(emf_frame(&dense), emf_frame(&at_96));
    assert_eq!(dense.raster(&budget()).unwrap().width, big.width, "the bitmap the Windows format takes");
    // The density is held to 48 to 768, and no number is 96.
    assert_eq!(png(&at_96.at_density(10_000.0)).width, 8 * small.width);
    assert_eq!(png(&at_96.at_density(1.0)).width, small.width.div_ceil(2));
    assert_eq!(png(&at_96.at_density(f64::NAN)).width, small.width);
}

#[test]
fn a_drawing_scale_of_1_to_10_keeps_paper_sizes() {
    bundled();
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": 10.0}));
    let id = rectangle(&mut s, 2.0, 2.0, 2.0, 1.0, "");
    let k = units_per_inch(doc(&s), 1);
    assert!((k - 10.0).abs() < 1.0e-9, "{k}");
    let corners = shape_corners(doc(&s), 1, id).unwrap();
    let (width, height) = ((corners[2].0 - corners[0].0) / k, (corners[2].1 - corners[0].1) / k);
    let image = png(&copied(&mut s));
    assert!(sized(&image, width, height), "{} by {} for {width} by {height} in", image.width, image.height);
    assert!(image.width < 400, "not 10 times the paper: {}", image.width);
}
