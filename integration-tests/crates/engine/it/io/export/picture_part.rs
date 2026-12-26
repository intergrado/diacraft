//! The part of a drawing that `file.export` writes: the page, the box round every
//! shape, or the shapes chosen, at the sizes R25 reads.

use std::path::Path;

use serde_json::{Value, json};

use super::picture_types::{R25, Raster, portrait, red, refuses, written};
use crate::draw::copy::clip_picture::{rectangle, svg_root, svg_size};
use crate::draw::shapes::edit_foreign::Dir;
use crate::run;

/// How many pixels of a part of a picture are white, red and green.
struct Bands {
    top: u32,
    bottom: u32,
}

/// The rows at the top and the bottom of the picture that hold no red pixel.
fn bands(picture: &Raster) -> Bands {
    let red_row = |y: u32| (0..picture.width).any(|x| matches!(picture.pixel(x, y), [r, g, b] if r > 180 && g < 90 && b < 90));
    let top = (0..picture.height).take_while(|&y| !red_row(y)).count();
    let bottom = (0..picture.height).rev().take_while(|&y| !red_row(y)).count();
    Bands { top: u32::try_from(top).unwrap(), bottom: u32::try_from(bottom).unwrap() }
}

fn part(answer: &Value, key: &str) -> f64 {
    answer["part"][key].as_f64().unwrap_or_else(|| panic!("no part.{key} in {answer}"))
}

/// Asserts the rectangle the answer gives, within a thousandth of an inch.
#[track_caller]
fn assert_part(answer: &Value, left: f64, bottom: f64, width: f64, height: f64) {
    let got = [part(answer, "left"), part(answer, "bottom"), part(answer, "width"), part(answer, "height")];
    let want = [left, bottom, width, height];
    assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.001), "{got:?}, wanted {want:?}");
}

fn size(answer: &Value) -> (u64, u64) {
    (answer["width"].as_u64().unwrap(), answer["height"].as_u64().unwrap())
}

#[test]
fn a_page_with_no_new_parameters_says_which_part_it_wrote() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let (answer, _) = written(&mut drawing.s, &dir, "a.png", json!({}));
    assert_eq!(answer["scope"], "page");
    assert_part(&answer, 0.0, 0.0, 8.5, 11.0);
    assert_eq!(size(&answer), (816, 1056));
}

#[test]
fn the_content_of_a_page_is_the_box_round_every_shape_and_not_the_page() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.png", json!({"scope": "content", "screen_ppi": 120}));
    assert_eq!(size(&answer), (541, 601));
    assert_part(&answer, 1.9948, 4.4948, 4.5104, 5.0104);
    let picture = Raster::of("a.png", &bytes);
    assert_eq!((picture.width, picture.height), (541, 601));
    assert_eq!(picture.pixel(120, 60), [255, 255, 255], "white paper where nothing is drawn");
}

#[test]
fn a_custom_resolution_and_a_dpi_of_300_make_603_by_303() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for (name, extra) in [("a.png", json!({"options": {"resolution": {"x": 300, "y": 300}}})), ("b.jpg", json!({"dpi": 300}))] {
        let mut params = drawing.selected();
        params.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let (answer, bytes) = written(&mut drawing.s, &dir, name, params);
        assert_eq!(size(&answer), (603, 303), "{name}");
        assert_eq!(answer["ppi"], json!({"x": 300.0, "y": 300.0}), "{name}");
        assert_eq!(Raster::of(name, &bytes).width, 603);
    }
}

#[test]
fn a_custom_size_in_inches_is_the_canvas_at_the_resolution_asked() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let mut params = drawing.selected();
    params["options"] = json!({"resolution": {"x": 100, "y": 100}, "size": {"width": 4, "height": 2, "unit": "in"}});
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.png", params);
    assert_eq!(size(&answer), (400, 200));
    assert_eq!(Raster::of("a.png", &bytes).height, 200);
}

#[test]
fn a_custom_size_in_pixels_keeps_the_proportion_of_the_part_between_white_bands() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let mut params = drawing.selected();
    params["options"] = json!({"size": {"width": 400, "height": 300, "unit": "px"}});
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.png", params);
    assert_eq!(size(&answer), (400, 300));
    let picture = Raster::of("a.png", &bytes);
    let found = bands(&picture);
    assert!((50..=54).contains(&found.top), "white above: {}", found.top);
    assert!((50..=54).contains(&found.bottom), "white below: {}", found.bottom);
    let columns = (0..400).filter(|&x| matches!(picture.pixel(x, 150), [r, g, _] if r > 180 && g < 90)).count();
    assert!((385..=400).contains(&columns), "the rectangle spans the width: {columns}");
}

#[test]
fn a_printer_resolution_is_the_printers_pixels_to_the_inch() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let mut params = drawing.selected();
    params["printer_ppi"] = json!(600);
    params["options"] = json!({"resolution": "printer"});
    let (answer, _) = written(&mut drawing.s, &dir, "a.png", params);
    assert_eq!(answer["ppi"], json!({"x": 600.0, "y": 600.0}));
    let (width, height) = size(&answer);
    assert!((1205..=1207).contains(&width) && (605..=607).contains(&height), "{width} by {height}");
}

/// Adds a background page to page 1 holding one blue rectangle as large as the page.
fn background(s: &mut diacraft_engine::Session) {
    let page = run(s, "page.add", json!({"name": "Backdrop", "background": true}))["id"].clone();
    run(s, "page.size", json!({"page": page, "width": 8.5, "height": 11}));
    run(s, "page.background", json!({"page": 1, "background": page}));
    let id = run(s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 4.25, "y": 5.5}))["id"].clone();
    run(s, "shape.resize", json!({"id": id, "page": page, "x": 0, "y": 0, "width": 8.5, "height": 11}));
    run(s, "shape.format", json!({"ids": [id], "page": page, "fill": "#0000ff", "weight": 0.75}));
}

#[test]
fn a_background_pages_rectangle_makes_the_content_the_page_and_a_selection_leaves_it_out() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    background(&mut drawing.s);
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.png", json!({"scope": "content", "screen_ppi": 120}));
    assert_eq!(size(&answer), (1021, 1321));
    assert_eq!(Raster::of("a.png", &bytes).pixel(60, 60), [0, 0, 255], "the background is blue");
    let params = drawing.selected();
    let (answer, bytes) = written(&mut drawing.s, &dir, "b.png", params);
    assert_eq!(size(&answer), (241, 121));
    assert_ne!(Raster::of("b.png", &bytes).pixel(5, 5), [0, 0, 255], "R alone, with no blue");
}

#[test]
fn another_pages_shapes_are_never_in_the_picture() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let (_, before) = written(&mut drawing.s, &dir, "a.png", json!({"scope": "content"}));
    run(&mut drawing.s, "page.add", json!({"name": "Later"}));
    run(&mut drawing.s, "shape.drop", json!({"master": "ellipse", "page": 2, "x": 4, "y": 4}));
    let (_, after) = written(&mut drawing.s, &dir, "b.png", json!({"page": 1, "scope": "content"}));
    assert_eq!(before, after);
}

#[test]
fn a_member_of_a_turned_group_selected_alone_lies_where_the_page_shows_it() {
    let dir = Dir::new();
    let mut s = portrait();
    let a = red(&mut s, 2.0, 4.0, 1.0, 0.5);
    let b = rectangle(&mut s, 4.0, 4.0, 1.0, 0.5, "");
    let group = run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].clone();
    run(&mut s, "shape.rotate", json!({"ids": [group], "angle": 90}));
    let (answer, _) = written(&mut s, &dir, "a.png", json!({"scope": "selection", "shapes": [a]}));
    // The group turns about its middle (3.5, 4.25), so the member stands upright below it.
    assert_part(&answer, 3.25 - 0.0052, 2.75 - 0.0052, 0.5104, 1.0104);
}

#[test]
fn content_counts_what_is_drawn_and_never_a_guide() {
    let dir = Dir::new();
    let mut s = portrait();
    red(&mut s, 2.0, 4.5, 2.0, 1.0);
    let off = rectangle(&mut s, -1.5, 4.5, 1.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [off], "weight": 0.75}));
    let hidden = rectangle(&mut s, 7.0, 1.0, 1.0, 1.0, "");
    run(&mut s, "layer.add", json!({"name": "hid", "page": 1, "visible": false}));
    run(&mut s, "layer.assign", json!({"ids": [hidden], "layers": [0]}));
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 0.5}));
    let (answer, _) = written(&mut s, &dir, "a.png", json!({"scope": "content"}));
    assert_part(&answer, -1.5052, 4.4948, 5.5104, 1.0104);
    assert!(off > 0);
}

#[test]
fn an_empty_page_and_a_selection_that_draws_nothing_are_refused_in_words() {
    let dir = Dir::new();
    let mut s = portrait();
    refuses(&mut s, &dir, "a.png", json!({"scope": "content"}), "nothing");
    refuses(&mut s, &dir, "a.svg", json!({"scope": "content"}), "nothing");
    let hidden = rectangle(&mut s, 1.0, 1.0, 1.0, 1.0, "");
    run(&mut s, "layer.add", json!({"name": "hid", "page": 1, "visible": false}));
    run(&mut s, "layer.assign", json!({"ids": [hidden], "layers": [0]}));
    refuses(&mut s, &dir, "a.png", json!({"scope": "selection", "shapes": [hidden]}), "nothing");
}

#[test]
fn shapes_are_for_a_selection_and_a_selection_needs_them() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let r = drawing.r;
    refuses(&mut drawing.s, &dir, "a.png", json!({"shapes": [r]}), "shapes");
    refuses(&mut drawing.s, &dir, "a.png", json!({"scope": "content", "shapes": [r]}), "shapes");
    refuses(&mut drawing.s, &dir, "a.png", json!({"scope": "selection"}), "shapes");
    refuses(&mut drawing.s, &dir, "a.png", json!({"scope": "everything"}), "scope");
    refuses(&mut drawing.s, &dir, "a.png", json!({"scope": "selection", "shapes": [999]}), "999");
    refuses(&mut drawing.s, &dir, "a.html", json!({"scope": "content"}), "scope");
}

#[test]
fn an_svg_of_a_part_has_its_size_and_a_pdf_of_a_selection_the_pages() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.svg", json!({"scope": "content"}));
    assert_eq!(answer["format"], "svg");
    assert_eq!(answer["scope"], "content");
    let (width, height) = svg_size(&svg_root(&bytes));
    assert!((width - part(&answer, "width") * 96.0).abs() < 0.01 && (height - part(&answer, "height") * 96.0).abs() < 0.01, "{width} {height}");
    let selected = json!({"scope": "selection", "shapes": [drawing.r]});
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.pdf", selected);
    assert_eq!(answer["format"], "pdf");
    // A selection of a PDF is published: one page as large as its page holds the shapes chosen.
    assert_eq!(crate::draw::copy::clip_picture::readback::read(&bytes).size, (612.0, 792.0));
    assert!(Path::new(&dir.path("a.pdf")).exists());
}

#[test]
fn an_svg_of_the_content_holds_a_hidden_layer_and_an_svg_of_a_selection_holds_none() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let hidden = rectangle(&mut drawing.s, 1.0, 1.0, 1.0, 1.0, "");
    run(&mut drawing.s, "layer.add", json!({"name": "hid", "page": 1, "visible": false}));
    run(&mut drawing.s, "layer.assign", json!({"ids": [hidden], "layers": [0]}));
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.svg", json!({"scope": "content"}));
    assert_eq!(answer["hidden_shapes"], 1, "{answer}");
    assert!(String::from_utf8(bytes).unwrap().contains("display=\"none\""));
    // The box is that of the drawn shapes: the hidden rectangle does not widen it.
    assert_part(&answer, 1.9948, 4.4948, 4.5104, 5.0104);
    let selected = json!({"scope": "selection", "shapes": [drawing.r, hidden]});
    let (answer, bytes) = written(&mut drawing.s, &dir, "b.svg", selected);
    assert!(answer.get("hidden_shapes").is_none(), "{answer}");
    assert!(!String::from_utf8(bytes).unwrap().contains("display=\"none\""));
}
