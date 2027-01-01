//! The web page's way to a sub-process page (vector): each shape that leads to a page of the file gets a link of its own, beside its drawing.
//!
//! The page is US Letter, unscaled unless a test says otherwise, with processes of the basic flowchart shapes, 1 by 0.75 in; `A` and the page "Two" it leads to are made by commands.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::drop_shape;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// The pixels of a paper inch of the web page.
const PX: f64 = 96.0;
/// The page's height in inches.
const HIGH: f64 = 11.0;

fn number(value: &Value) -> u32 {
    u32::try_from(value.as_u64().unwrap_or_else(|| panic!("not a number: {value}"))).unwrap()
}

/// A US Letter drawing with one empty page.
fn letter() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11}));
    s
}

fn page_add(s: &mut Session, name: &str) -> u32 {
    number(&run(s, "page.add", json!({"name": name}))["id"])
}

/// A process with its pin at (`x`, `y`) on the first page.
fn process(s: &mut Session, x: f64, y: f64) -> u32 {
    drop_shape(s, "process", x, y)
}

fn link(s: &mut Session, id: u32, links: Value) {
    run(s, "hyperlink.add", json!({"ids": [id], "links": links, "page": 1}));
}

fn export(s: &mut Session, params: Value) -> (Value, String) {
    let dir = Dir::new();
    let mut params = params;
    params["path"] = json!(dir.path("plan.html"));
    let answer = run(s, "file.export", params);
    (answer, String::from_utf8(dir.read("plan.html")).unwrap())
}

/// The picture of page `page`: from its `<svg` to the end of it, so that the links of the data table below are not read.
fn picture(html: &str, page: u32) -> &str {
    let section = &html[html.find(&format!("<section id=\"page-{page}\">")).unwrap()..];
    let from = section.find("<svg ").unwrap();
    &section[from..from + section[from..].find("</svg>").unwrap()]
}

/// The markers of a picture, each from its opening tag to its closing one.
fn markers(picture: &str) -> Vec<&str> {
    picture
        .match_indices("<a href=\"#page-")
        .filter(|(at, _)| picture[*at..].split('>').next().unwrap().contains(" aria-label=\"Open page "))
        .map(|(at, _)| &picture[at..at + picture[at..].find("</a>").unwrap() + 4])
        .collect()
}

fn attribute(element: &str, name: &str) -> f64 {
    let needle = format!(" {name}=\"");
    let at = element.find(&needle).unwrap_or_else(|| panic!("no {name} in {element}")) + needle.len();
    element[at..at + element[at..].find('"').unwrap()].parse().unwrap()
}

/// The square of a marker in pixels: its left and top edge and its side.
fn square(marker: &str) -> (f64, f64, f64) {
    let rect = &marker[marker.find("<rect ").unwrap()..];
    let rect = &rect[..rect.find('>').unwrap()];
    assert!((attribute(rect, "width") - attribute(rect, "height")).abs() < 1e-9, "the figure is a square: {rect}");
    (attribute(rect, "x"), attribute(rect, "y"), attribute(rect, "width"))
}

/// The square a marker takes, from the corner of a box in page inches: `right` is the x of the square's left edge and `bottom` the y of its lower edge.
fn square_at(left: f64, bottom: f64) -> (f64, f64, f64) {
    (left * PX, (HIGH - bottom - 0.15) * PX, 0.15 * PX)
}

fn close(got: (f64, f64, f64), want: (f64, f64, f64)) {
    for (g, w) in [(got.0, want.0), (got.1, want.1), (got.2, want.2)] {
        assert!((g - w).abs() < 0.01, "got {got:?}, want {want:?}");
    }
}

/// First half: the shape keeps its link to the web address, and one more link stands beside it, after all the shapes of the page.
#[test]
fn a_shape_with_a_web_address_as_its_default_link_gets_a_second_link_to_its_page() {
    let mut s = letter();
    let b = process(&mut s, 3.5, 8.0);
    process(&mut s, 5.5, 8.0);
    let two = page_add(&mut s, "Two");
    link(&mut s, b, json!([{"address": "https://example.com/", "default": true}, {"sub_address": "Two"}]));
    let (answer, html) = export(&mut s, json!({}));
    assert_eq!(answer["links"], json!({"written": 3, "refused": 0}), "the address, the row in the table and the marker: {html}");
    let drawn = picture(&html, 1);
    let found = markers(drawn);
    assert_eq!(found.len(), 1, "{drawn}");
    let marker = found[0];
    assert!(marker.starts_with(&format!("<a href=\"#page-{two}\" aria-label=\"Open page &quot;Two&quot;\">")), "{marker}");
    assert!(marker.contains("<title>Open page &quot;Two&quot;</title>"), "{marker}");
    assert!(marker.contains("<path "), "the arrow and its line: {marker}");
    let at = drawn.find(marker).unwrap();
    let (web, end) = (drawn.find("<a href=\"https://example.com/\"").unwrap(), drawn.find("</a>").unwrap());
    assert!(web < end && end < at, "beside the shape's own link, never inside it");
    assert!(!marker["<a ".len()..].contains("<a "), "nothing of the drawing is inside the marker");
    assert!(!marker.contains("<g"), "{marker}");
    assert!(at > drawn.rfind("</g>").unwrap(), "after all the shapes of the page");
    close(square(marker), square_at(4.0 - 0.05 - 0.15, 7.625 + 0.05));
    check_session(&s).unwrap();
}

/// Second half: with the page the link names left out of the file there is no marker, and the row is refused as it is today.
#[test]
fn a_page_the_file_leaves_out_gives_no_marker_and_is_counted_as_it_was() {
    let mut s = letter();
    let b = process(&mut s, 3.5, 8.0);
    page_add(&mut s, "Two");
    link(&mut s, b, json!([{"address": "https://example.com/", "default": true}, {"sub_address": "Two"}]));
    let (answer, html) = export(&mut s, json!({"pages": [1]}));
    assert_eq!(answer["links"], json!({"written": 1, "refused": 1}));
    assert!(markers(picture(&html, 1)).is_empty());
    assert!(!html.contains("Open page"), "{html}");
}

/// The marker stands right of a box less than 0.5 in wide or 0.3 in high, and inside one of 0.5 by 0.3 in.
#[test]
fn a_small_box_has_its_marker_right_of_it() {
    for (width, height) in [(0.4, 0.75), (1.0, 0.25), (0.5, 0.3)] {
        let mut s = letter();
        let b = process(&mut s, 3.5, 8.0);
        run(&mut s, "shape.size", json!({"ids": [b], "width": width, "height": height}));
        page_add(&mut s, "Two");
        link(&mut s, b, json!([{"sub_address": "Two"}]));
        let (_, html) = export(&mut s, json!({"details": false}));
        let found = markers(picture(&html, 1));
        assert_eq!(found.len(), 1, "{width} by {height}");
        let (x1, y0) = (3.5 + width / 2.0, 8.0 - height / 2.0);
        let left = if width < 0.5 || height < 0.3 { x1 + 0.05 } else { x1 - 0.05 - 0.15 };
        close(square(found[0]), square_at(left, y0 + 0.05));
    }
}

/// A turned shape's box is the upright box of its corners.
#[test]
fn a_turned_shape_has_its_marker_in_the_corner_of_its_upright_box() {
    let mut s = letter();
    let b = process(&mut s, 3.5, 8.0);
    run(&mut s, "shape.rotate", json!({"ids": [b], "angle": 30}));
    page_add(&mut s, "Two");
    link(&mut s, b, json!([{"sub_address": "Two"}]));
    let (_, html) = export(&mut s, json!({}));
    let turn = 30.0_f64.to_radians();
    let half_wide = 0.5 * turn.cos() + 0.375 * turn.sin();
    let half_high = 0.5 * turn.sin() + 0.375 * turn.cos();
    let found = markers(picture(&html, 1));
    assert_eq!(found.len(), 1, "{html}");
    close(square(found[0]), square_at(3.5 + half_wide - 0.05 - 0.15, 8.0 - half_high + 0.05));
}

/// A shape that stands in a group leads to no page, though the group, a linked one, does.
#[test]
fn a_shape_inside_a_linked_group_has_no_marker_and_the_group_has_one() {
    let mut s = letter();
    let (a, b) = (process(&mut s, 1.5, 8.0), process(&mut s, 3.5, 8.0));
    page_add(&mut s, "Two");
    link(&mut s, a, json!([{"sub_address": "Two"}]));
    let group = number(&run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"]);
    link(&mut s, group, json!([{"address": "https://example.com/", "default": true}, {"sub_address": "Two"}]));
    let (answer, html) = export(&mut s, json!({"details": false}));
    let drawn = picture(&html, 1);
    let found = markers(drawn);
    assert_eq!(found.len(), 1, "the group's alone: {drawn}");
    close(square(found[0]), square_at(4.0 - 0.05 - 0.15, 7.625 + 0.05));
    assert_eq!(answer["links"]["written"], 2, "the group's address and its marker: {answer}");
    assert!(drawn.trim_end().ends_with(found[0]), "the marker stands last, after the group and its link: {drawn}");
}

/// A page's name from a file is text, escaped in the web page, never markup.
#[test]
fn a_page_name_with_marks_of_markup_is_escaped() {
    let mut s = letter();
    let b = process(&mut s, 3.5, 8.0);
    page_add(&mut s, "a<b \"c\" & d");
    link(&mut s, b, json!([{"sub_address": "a<b \"c\" & d"}]));
    let (_, html) = export(&mut s, json!({}));
    let found = markers(picture(&html, 1));
    assert_eq!(found.len(), 1, "{html}");
    let said = "Open page &quot;a&lt;b &quot;c&quot; &amp; d&quot;";
    assert!(found[0].contains(&format!(" aria-label=\"{said}\"")) && found[0].contains(&format!("<title>{said}</title>")), "{}", found[0]);
    assert!(!html.contains("a<b"), "the name is nowhere as markup");
}

/// The file still runs nothing and fetches nothing.
#[test]
fn a_file_with_markers_runs_and_fetches_nothing() {
    let mut s = letter();
    let b = process(&mut s, 3.5, 8.0);
    page_add(&mut s, "Two");
    link(&mut s, b, json!([{"sub_address": "Two"}]));
    let (_, html) = export(&mut s, json!({}));
    assert_eq!(markers(picture(&html, 1)).len(), 1);
    for forbidden in ["<script", "<iframe", "<object", "<embed", "<link", "javascript:", " src=\"http", " onclick"] {
        assert!(!html.contains(forbidden), "{forbidden}");
    }
}

/// The square is 0.15 in on paper whatever the drawing's scale, and the box is read on paper.
#[test]
fn the_marker_is_measured_on_paper_on_a_scaled_page() {
    let mut s = letter();
    run(&mut s, "page.scale", json!({"paper": 1, "drawing": 10}));
    let b = process(&mut s, 3.5, 8.0);
    // The commands take inches of paper: 1 by 0.5 in with its pin at (3.5, 8), which the drawing holds as 10 by 5 in at (35, 80).
    run(&mut s, "shape.size", json!({"ids": [b], "width": 1, "height": 0.5}));
    page_add(&mut s, "Two");
    link(&mut s, b, json!([{"sub_address": "Two"}]));
    let (_, html) = export(&mut s, json!({"details": false}));
    let found = markers(picture(&html, 1));
    assert_eq!(found.len(), 1);
    close(square(found[0]), square_at(4.0 - 0.05 - 0.15, 7.75 + 0.05));
}

/// A shape whose layers are all hidden is not drawn and has no marker.
#[test]
fn a_shape_on_a_hidden_layer_has_no_marker() {
    let mut s = letter();
    run(&mut s, "layer.add", json!({"name": "Hidden", "visible": false}));
    let b = process(&mut s, 3.5, 8.0);
    page_add(&mut s, "Two");
    link(&mut s, b, json!([{"sub_address": "Two"}]));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Hidden"]}));
    let (answer, html) = export(&mut s, json!({"details": false}));
    assert!(markers(picture(&html, 1)).is_empty());
    assert_eq!(answer["links"]["written"], 0, "{answer}");
}

/// A link to a page that is not in the drawing leads nowhere.
#[test]
fn a_link_to_a_missing_page_gives_no_marker() {
    let mut s = letter();
    let b = process(&mut s, 3.5, 8.0);
    link(&mut s, b, json!([{"sub_address": "Nowhere"}]));
    let (_, html) = export(&mut s, json!({}));
    assert!(markers(picture(&html, 1)).is_empty());
}
