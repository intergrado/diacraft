//! A cropped picture keeps its crop as formulas of the box, so that a resize keeps it.
use super::super::support::*;
use super::{image, scene};
use diacraft_doc::{Cell, CellName, Value as Stored};
use diacraft_scenejson::{Limits, Read, read};
use serde_json::{Value, json};
use std::sync::Arc;

fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut v = Vec::new();
    {
        let mut e = png::Encoder::new(&mut v, width, height);
        e.set_color(png::ColorType::Grayscale);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&vec![0; (width * height) as usize]).unwrap();
    }
    v
}

fn crop(x: f64, y: f64, width: f64, height: f64, natural: (f64, f64)) -> Value {
    json!({"x":x,"y":y,"width":width,"height":height,"naturalWidth":natural.0,"naturalHeight":natural.1})
}

fn opened_with(bytes: &[u8], mime: &str, box_px: (f64, f64), crop: Value, flip: bool) -> Read {
    let mut e = image("a", "pic");
    (e["width"], e["height"], e["crop"]) = (json!(box_px.0), json!(box_px.1), crop);
    if flip {
        e["scale"] = json!([-1, 1]);
    }
    read(&scene(&[e], bytes, mime), &Limits::default()).unwrap()
}

fn opened(natural: (u32, u32), box_px: (f64, f64), crop: Value) -> Read {
    opened_with(&picture(natural.0, natural.1), "image/png", box_px, crop, false)
}

/// The picture's width, height and offsets are these shares of a box of `size` inches.
fn assert_placed(r: &Read, size: (f64, f64), shares: [f64; 4], case: &Value) {
    let sides = [size.0, size.1, size.0, size.1];
    for ((name, share), side) in ["ImgWidth", "ImgHeight", "ImgOffsetX", "ImgOffsetY"].into_iter().zip(shares).zip(sides) {
        let got = number(&r.doc, 1, name);
        assert!((got - share * side).abs() < 1e-8, "{case}: {name} is {got}, not {}", share * side);
    }
}

fn has_crop_cells(r: &Read) -> bool {
    let sheet = &r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet;
    ["ImgWidth", "ImgHeight", "ImgOffsetX", "ImgOffsetY"].into_iter().any(|name| sheet.cells.get(name).is_some())
}

fn resize(r: &mut Read, width: f64, height: f64) {
    let page = Arc::make_mut(r.doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("Width", width), ("Height", height)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Stored::from_number(value).unwrap()));
    }
    let done = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert!(!done.budget_exhausted && !done.memory_exhausted);
}

/// And three crops of a picture of 80 by 60 natural pixels: the lower right quarter, the middle and the upper half.
#[test]
fn a_crop_is_placed_in_the_box_and_stays_there_after_a_resize() {
    // The picture's natural size, the box, the crop, and the picture's width, height and offsets as shares of the box.
    let cases = [
        ((100, 100), (50., 100.), crop(25., 0., 50., 100., (100., 100.)), [2., 1., -0.5, 0.]),
        ((80, 60), (120., 90.), crop(40., 30., 40., 30., (80., 60.)), [2., 2., -1., 0.]),
        ((80, 60), (120., 90.), crop(20., 15., 40., 30., (80., 60.)), [2., 2., -0.5, -0.5]),
        ((80, 60), (120., 45.), crop(0., 0., 80., 30., (80., 60.)), [1., 2., 0., -1.]),
    ];
    for (natural, (width, height), case, shares) in cases {
        let mut r = opened(natural, (width, height), case.clone());
        assert!(r.report.notes.is_empty(), "{case}: {:?}", r.report.notes);
        assert_placed(&r, (width / 96., height / 96.), shares, &case);
        resize(&mut r, 3., 2.);
        assert_placed(&r, (3., 2.), shares, &case);
    }
}

#[test]
fn a_flipped_picture_keeps_its_crop_and_its_flip() {
    let case = crop(25., 0., 50., 100., (100., 100.));
    let r = opened_with(&picture(100, 100), "image/png", (50., 100.), case.clone(), true);
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    assert_eq!(number(&r.doc, 1, "FlipX"), 1.);
    assert_placed(&r, (50. / 96., 100. / 96.), [2., 1., -0.5, 0.], &case);
}

/// A vector picture states no pixels: the natural size is the one the crop names.
#[test]
fn a_crop_of_a_drawing_is_taken_by_the_natural_size_it_names() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"><rect width="4" height="4"/></svg>"#;
    let case = crop(40., 30., 40., 30., (80., 60.));
    let r = opened_with(svg, "image/svg+xml", (120., 90.), case.clone(), false);
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    assert_placed(&r, (120. / 96., 90. / 96.), [2., 2., -1., 0.], &case);
}

#[test]
fn a_crop_of_the_whole_picture_adds_nothing() {
    let r = opened((80, 60), (120., 90.), crop(0., 0., 80., 60., (80., 60.)));
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    assert!(!has_crop_cells(&r));
}

/// A crop that names no part of this picture is left off and counted, and the whole picture fills the box.
#[test]
fn a_crop_that_cannot_be_is_left_off_and_counted() {
    let natural = (80., 60.);
    let cases = [
        crop(0., 0., 40., 30., (0., 0.)),
        crop(0., 0., 40., 30., (-80., 60.)),
        crop(0., 0., 40., 30., (100., 100.)),
        crop(0., 0., 0., 30., natural),
        crop(0., 0., 40., -30., natural),
        crop(0., 0., 0.001, 30., natural),
        json!({"x":0,"y":0,"width":40,"height":30}),
        json!({"x":"0","y":0,"width":40,"height":30,"naturalWidth":80,"naturalHeight":60}),
        json!("crop"),
    ];
    for case in cases {
        let r = opened((80, 60), (120., 90.), case.clone());
        assert!(!has_crop_cells(&r), "{case}");
        assert_eq!(r.report.notes["scenejson_image_crop_approximated"].count, 1, "{case}");
    }
}
