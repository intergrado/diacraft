//! A line whose two ends are one point counts for the area of a drawing where it is, half its line weight round it, and never at the page's corner.

use std::path::Path;
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::draw::ClipboardPicture;
use serde_json::{Value, json};

use super::picture_types::{Raster, written};
use crate::draw::copy::clip_picture::{svg_root, svg_size};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, run};

/// The line weight of the drawings here, in inches.
const WEIGHT: f64 = 0.01;

fn weigh(s: &mut Session, id: u32, inches: f64) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LineWeight", "formula": format!("{inches} in")}));
}

fn line(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u32 {
    let made = run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[from.0, from.1], [to.0, to.1]]}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    weigh(s, id, WEIGHT);
    id
}

/// A line drawn from (`x`, `y`) whose end is then put on its begin.
fn collapsed(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = line(s, (x, y), (x + 1.0, y));
    for (cell, formula) in [("EndX", "BeginX"), ("EndY", "BeginY")] {
        run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
    }
    id
}

/// A rectangle of 1 in, its middle at (4, 6).
fn square(s: &mut Session) -> u32 {
    let made = run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3.5, 5.5], [4.5, 6.5]]}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    weigh(s, id, WEIGHT);
    id
}

/// What `file.export` of the content of page 1 answers and writes. A PNG is made at 96 dpi; an SVG and a PDF take no `dpi`.
fn content(s: &mut Session, dir: &Dir, name: &str, extra: Value) -> (Value, Vec<u8>) {
    let mut params = json!({"scope": "content"});
    if Path::new(name).extension().is_some_and(|e| e == "png") {
        params["dpi"] = json!(96);
    }
    params.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    written(s, dir, name, params)
}

/// Asserts the rectangle the answer gives, within a thousandth of an inch.
#[track_caller]
fn assert_part(answer: &Value, want: [f64; 4]) {
    let got = ["left", "bottom", "width", "height"].map(|key| answer["part"][key].as_f64().unwrap_or_else(|| panic!("no part.{key} in {answer}")));
    assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.001), "{got:?}, wanted {want:?}");
}

#[track_caller]
fn assert_size(bytes: &[u8], want: (u32, u32)) {
    let picture = Raster::of("a.png", bytes);
    assert_eq!((picture.width, picture.height), want);
}

#[test]
fn a_line_of_no_length_inside_a_box_leaves_the_content_at_the_box() {
    let (mut s, dir) = (blank_session(), Dir::new());
    square(&mut s);
    collapsed(&mut s, 4.5, 6.5);
    let (answer, bytes) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [3.495, 5.495, 1.01, 1.01]);
    assert_size(&bytes, (97, 97));
}

#[test]
fn a_line_of_no_length_beside_a_box_widens_the_content_to_its_own_point() {
    let (mut s, dir) = (blank_session(), Dir::new());
    square(&mut s);
    collapsed(&mut s, 6.0, 7.0);
    let (answer, _) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [3.495, 5.495, 2.51, 1.51]);
}

#[test]
fn a_line_of_no_length_alone_on_a_page_counts_with_its_point_and_half_its_weight() {
    let (mut s, dir) = (blank_session(), Dir::new());
    collapsed(&mut s, 4.5, 6.5);
    let (answer, bytes) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [4.495, 6.495, WEIGHT, WEIGHT]);
    assert_size(&bytes, (1, 1));
}

#[test]
fn a_page_of_nothing_but_lines_of_no_length_has_a_picture_round_their_points() {
    let (mut s, dir) = (blank_session(), Dir::new());
    for (x, y) in [(1.0, 1.0), (3.0, 2.0), (2.0, 4.0)] {
        collapsed(&mut s, x, y);
    }
    let (answer, _) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [0.995, 0.995, 2.01, 3.01]);
}

#[test]
fn a_thick_line_of_no_length_counts_with_half_its_weight_round_its_point() {
    let (mut s, dir) = (blank_session(), Dir::new());
    let id = collapsed(&mut s, 4.5, 6.5);
    weigh(&mut s, id, 0.25);
    let (answer, bytes) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [4.375, 6.375, 0.25, 0.25]);
    assert_size(&bytes, (24, 24));
}

#[test]
fn a_line_of_no_length_with_heads_at_both_ends_stays_at_its_point() {
    let (mut s, dir) = (blank_session(), Dir::new());
    let id = collapsed(&mut s, 4.5, 6.5);
    for cell in ["BeginArrow", "EndArrow"] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": "4"}));
    }
    let (answer, _) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [4.495, 6.495, WEIGHT, WEIGHT]);
}

#[test]
fn a_group_with_a_line_of_no_length_and_a_turned_one_keep_the_content_at_their_shapes() {
    let (mut s, dir) = (blank_session(), Dir::new());
    let (rect, dot) = (square(&mut s), collapsed(&mut s, 6.0, 6.0));
    let group = run(&mut s, "shape.group", json!({"ids": [rect, dot], "page": 1}))["id"].clone();
    let (answer, _) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [3.495, 5.495, 2.51, 1.01]);
    run(&mut s, "sheet.set_cell", json!({"id": group, "page": 1, "cell": "Angle", "formula": "90 deg"}));
    let (answer, _) = content(&mut s, &dir, "b.png", json!({}));
    assert_part(&answer, [4.245, 4.745, 1.01, 2.51]);
}

#[test]
fn a_selection_and_a_copy_as_a_picture_take_a_line_of_no_length_at_its_point() {
    let (mut s, dir) = (blank_session(), Dir::new());
    square(&mut s);
    let dot = collapsed(&mut s, 6.0, 7.0);
    let (answer, _) = written(&mut s, &dir, "a.png", json!({"scope": "selection", "shapes": [dot], "dpi": 96}));
    assert_part(&answer, [5.995, 6.995, WEIGHT, WEIGHT]);
    let picture = ClipboardPicture::of_content(s.document().unwrap(), 1).unwrap();
    let (width, height) = picture.exact_inches(Duration::from_secs(600)).unwrap();
    assert!((width - 2.51).abs() < 0.001 && (height - 1.51).abs() < 0.001, "{width} by {height}");
}

#[test]
fn the_svg_and_the_pdf_of_the_content_are_the_box_without_the_page_corner() {
    let (mut s, dir) = (blank_session(), Dir::new());
    square(&mut s);
    collapsed(&mut s, 4.5, 6.5);
    let (answer, bytes) = content(&mut s, &dir, "a.svg", json!({}));
    assert_part(&answer, [3.495, 5.495, 1.01, 1.01]);
    let (width, height) = svg_size(&svg_root(&bytes));
    assert!((96.0..=98.0).contains(&width) && (96.0..=98.0).contains(&height), "{width} by {height}");
    let (answer, _) = content(&mut s, &dir, "a.pdf", json!({}));
    assert_part(&answer, [3.495, 5.495, 1.01, 1.01]);
}

#[test]
fn a_line_of_one_inch_is_as_it_was() {
    let (mut s, dir) = (blank_session(), Dir::new());
    line(&mut s, (4.0, 6.0), (5.0, 6.0));
    let (answer, bytes) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [3.995, 5.995, 1.01, WEIGHT]);
    assert_size(&bytes, (97, 1));
}

#[test]
fn fit_to_drawing_takes_a_line_of_no_length_at_its_point() {
    let fitted = |with_line: bool| {
        let mut s = blank_session();
        square(&mut s);
        if with_line {
            collapsed(&mut s, 4.5, 6.5);
        }
        run(&mut s, "page.fit_to_drawing", json!({}))
    };
    assert_eq!(fitted(true), fitted(false));
}

#[test]
fn an_alignment_takes_the_box_of_a_line_of_no_length_as_its_point() {
    let (mut s, dir) = (blank_session(), Dir::new());
    let (rect, dot) = (square(&mut s), collapsed(&mut s, 6.0, 7.0));
    run(&mut s, "shape.align", json!({"ids": [rect, dot], "how": "left", "page": 1}));
    let (answer, _) = content(&mut s, &dir, "a.png", json!({}));
    assert_part(&answer, [3.495, 5.495, 1.01, 1.51]);
}
