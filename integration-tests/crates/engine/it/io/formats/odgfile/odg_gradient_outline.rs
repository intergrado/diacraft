//! A gradient that turns with a shape that is no rectangle, saved as `.odg`: another program lays it in the upright box round the filled outline as it stands on the page,
//! not round the frame, so between the quarter turns the stops are placed by the two boxes of the outline. The numbers come from the rule worked out by hand: the outline
//! boxes, the factor along the gradient and the shift of its middle.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::{Dir, part_of};

/// An ellipse, 2 in by 1 in.
const ELLIPSE: ([f64; 2], [f64; 2]) = ([1.0, 3.0], [3.0, 4.0]);

fn first_page(s: &Session) -> u64 {
    u64::from(s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id)
}

fn new_drawing() -> (Dir, Session, u64) {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let page = first_page(&s);
    (dir, s, page)
}

/// The shape that the tool `tool` draws from `from` to `to`, with a gradient from white to blue of `FillGradientAngle` `angle` that turns with it.
fn shape(s: &mut Session, page: u64, tool: &str, (from, to): ([f64; 2], [f64; 2]), angle: f64) -> u64 {
    let id = run(s, "shape.draw", json!({ "page": page, "tool": tool, "points": [from, to] }))["id"].as_u64().unwrap();
    let stops = json!([{ "position": 0, "color": "#FFFFFF" }, { "position": 1, "color": "#1F3F7F" }]);
    run(s, "shape.gradient", json!({ "ids": [id], "page": page, "angle": angle, "rotate_with_shape": true, "stops": stops }));
    id
}

fn set(s: &mut Session, page: u64, id: u64, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": cell, "formula": formula }));
}

/// A rectangle whose two top corners (rows of shares of the size) are moved to `x` shares of the width and `y` of the height: a triangle, a half-filled frame or an outline that leaves its frame.
fn cut(s: &mut Session, page: u64, id: u64, (left, right): (f64, f64), y: f64) {
    for (row, x) in [(3, right), (4, left)] {
        set(s, page, id, &format!("Geometry1.X{row}"), &format!("{x}"));
        set(s, page, id, &format!("Geometry1.Y{row}"), &format!("{y}"));
    }
}

fn turn(s: &mut Session, page: u64, id: u64, angle: f64) {
    run(s, "shape.rotate", json!({ "ids": [id], "angle": angle, "page": page }));
}

/// Whether the file names our definition of a linear gradient with `draw:angle` `tenths` of a degree, white at the place `white` and blue at `blue`.
fn names(dir: &Dir, tenths: u32, (white, blue): (i32, i32)) -> bool {
    let bytes = dir.read("a.odg");
    let markup = format!("{}{}", part_of(&bytes, "content.xml"), part_of(&bytes, "styles.xml"));
    markup.contains(&format!(r#"draw:fill-gradient-name="DiaCraft_20_gradient_20_0_20_{tenths}_20_ffffffp{white}_20_1f3f7fp{blue}""#))
}

fn styles(dir: &Dir) -> String {
    part_of(&dir.read("a.odg"), "styles.xml")
}

fn save_as(s: &mut Session, dir: &Dir) {
    run(s, "file.save_as", json!({ "path": dir.path("a.odg") }));
}

fn gradient(s: &mut Session, page: u64, id: u64) -> Value {
    run(s, "shape.formatting", json!({ "ids": [id], "page": page }))["shapes"][0]["gradient"].clone()
}

fn reopened(dir: &Dir) -> (Session, u64) {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path("a.odg") }));
    let page = first_page(&s);
    (s, page)
}

#[test]
fn an_ellipse_has_its_stops_placed_by_the_box_round_its_outline() {
    // (The angle of the cells, the turn, the angle of the definition and the places of white and blue.)
    for (angle, turned, tenths, places) in
        [(0.0, 30.0, 1200, (50, 950)), (45.0, 45.0, 716, (184, 816)), (45.0, 30.0, 566, (217, 783)), (0.0, 90.0, 1800, (0, 1000))]
    {
        let (dir, mut s, page) = new_drawing();
        let id = shape(&mut s, page, "ellipse", ELLIPSE, angle);
        turn(&mut s, page, id, turned);
        save_as(&mut s, &dir);
        assert!(names(&dir, tenths, places), "{angle} turned {turned}: {}", styles(&dir));
    }
}

#[test]
fn a_triangle_has_its_middle_shifted_too() {
    for (angle, tenths, places) in [(0.0, 1200, (0, 916)), (45.0, 566, (55, 630))] {
        let (dir, mut s, page) = new_drawing();
        let id = shape(&mut s, page, "rectangle", ([1.0, 3.0], [3.0, 4.0]), angle);
        cut(&mut s, page, id, (0.5, 0.5), 1.0);
        turn(&mut s, page, id, 30.0);
        let before = gradient(&mut s, page, id);
        save_as(&mut s, &dir);
        assert!(names(&dir, tenths, places), "{angle}: {}", styles(&dir));
        // Read back, the cells are those that were saved.
        let (mut again, page) = reopened(&dir);
        assert_eq!(gradient(&mut again, page, id), before);
    }
}

#[test]
fn an_outline_that_does_not_fill_its_frame_or_leaves_it_has_its_own_boxes() {
    for (right, y, places) in [(1.0, 0.5, (232, 768)), (1.5, 1.0, (211, 860))] {
        let (dir, mut s, page) = new_drawing();
        let id = shape(&mut s, page, "rectangle", ([1.0, 3.0], [2.0, 5.0]), 90.0);
        cut(&mut s, page, id, (0.0, right), y);
        turn(&mut s, page, id, 30.0);
        save_as(&mut s, &dir);
        assert!(names(&dir, 300, places), "top right at {right}, top at {y}: {}", styles(&dir));
    }
}

#[test]
fn a_member_of_a_turned_group_has_its_stops_placed_by_its_outline() {
    let (dir, mut s, page) = new_drawing();
    let ids = [shape(&mut s, page, "ellipse", ELLIPSE, 0.0), shape(&mut s, page, "ellipse", ([1.0, 5.0], [3.0, 6.0]), 0.0)];
    let group = run(&mut s, "shape.group", json!({ "ids": ids, "page": page }))["id"].as_u64().unwrap();
    turn(&mut s, page, group, 30.0);
    save_as(&mut s, &dir);
    assert!(names(&dir, 1200, (50, 950)), "{}", styles(&dir));
}

#[test]
fn a_resize_and_an_edit_of_a_point_change_the_definition_and_an_open_shape_keeps_it() {
    let (dir, mut s, page) = new_drawing();
    let id = shape(&mut s, page, "rectangle", ([1.0, 3.0], [3.0, 4.0]), 0.0);
    cut(&mut s, page, id, (0.5, 0.5), 1.0);
    turn(&mut s, page, id, 30.0);
    save_as(&mut s, &dir);
    let saved = dir.read("a.odg");
    let (mut opened, page) = reopened(&dir);
    // A save with no edit keeps the bytes.
    run(&mut opened, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), saved);
    // Twice the size in both directions: the same proportions, the same places.
    run(&mut opened, "shape.resize", json!({ "page": page, "id": id, "x": 1.0, "y": 3.0, "width": 4.0, "height": 2.0 }));
    run(&mut opened, "file.save", json!({}));
    assert!(names(&dir, 1200, (0, 916)), "{}", styles(&dir));
    // The point at the top moves to the left edge: a right-angled triangle.
    cut(&mut opened, page, id, (0.0, 0.0), 1.0);
    let before = gradient(&mut opened, page, id);
    run(&mut opened, "file.save", json!({}));
    assert!(names(&dir, 1200, (178, 1000)), "{}", styles(&dir));
    assert!(!styles(&dir).contains("p916\""), "the definition that no style names is gone: {}", styles(&dir));
    let (mut again, page) = reopened(&dir);
    assert_eq!(gradient(&mut again, page, id), before);
}
