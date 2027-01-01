//! **The line of a tree's style is one straight leg**, for each of its four directions: from connection point to connection point, from whole shape to whole shape, and
//! with one end free. One between two free places, one from a shape to itself, one with a shape in its way, a curve and a line of an `.odg` drawing have corners.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::flow_turns::{assert_none, drawing, joined, off, point};
use super::turns::{A, BOTTOM, LEFT, RIGHT, SIZE, TOP, boxed};
use crate::draw::shapes::edit::{doc, geometry};
use crate::run;
use crate::support::odg_build::Dir;

/// The four codes of the style, in the order of `RouteStyle`: 7, 8, 14 and 15.
const TREES: [(u32, &str); 4] = [(7, "top_to_bottom"), (8, "left_to_right"), (14, "bottom_to_top"), (15, "right_to_left")];
/// The middle of the second box, to the right of box A and under it.
const B: P = (7.5, 3.5);

type P = (f64, f64);

/// A page of the style whose code is `code`, which the command names by `direction`.
fn tree((code, direction): (u32, &str)) -> Session {
    let mut s = drawing(json!({"style": "tree", "direction": direction, "between_shapes": {"x": 0.375, "y": 0.375}}));
    assert_eq!(run(&mut s, "sheet.cell", json!({"page": 1, "cell": "RouteStyle"}))["value"].as_f64(), Some(f64::from(code)), "{direction}");
    s
}

/// The place of point `index` of a box of the usual size with its middle at `at`.
fn place(at: P, index: u32) -> P {
    let (right, up) = [(0.0, -0.5), (0.5, 0.0), (0.0, 0.5), (-0.5, 0.0)][index as usize];
    (at.0 + right * SIZE.0, at.1 + up * SIZE.1)
}

fn free((x, y): P) -> Value {
    json!({"x": x, "y": y})
}

/// What is wrong with a new line between two boxes at A and at `b` on a page of each of the four styles. `ends` gives the line's two ends from the ids of the boxes, and its path from the direction.
fn on_each_tree(what: &str, b: P, ends: impl Fn(u32, u32) -> [Value; 2], want: impl Fn(&str) -> Vec<P>) -> Vec<Option<String>> {
    let on_one = |style: (u32, &str)| {
        let mut s = tree(style);
        let (first, second) = (boxed(&mut s, A, SIZE), boxed(&mut s, b, SIZE));
        let [from, to] = ends(first, second);
        let line = joined(&mut s, from, to);
        off(&format!("{what}, style {}", style.0), &mut s, line, &want(style.1))
    };
    TREES.map(on_one).into()
}

/// The middles of the sides of A and of the box at B that face each other along the flow of `direction`.
fn facing(direction: &str) -> [P; 2] {
    let is_level = matches!(direction, "left_to_right" | "right_to_left");
    if is_level { [place(A, RIGHT), place(B, LEFT)] } else { [place(A, BOTTOM), place(B, TOP)] }
}

// ---- one leg ----

#[test]
fn from_any_point_to_any_point_the_line_is_one_straight_leg() {
    let sides = [BOTTOM, RIGHT, TOP, LEFT];
    let mut wrong = Vec::new();
    for (p, q) in sides.into_iter().flat_map(|p| sides.map(|q| (p, q))) {
        wrong.extend(on_each_tree(&format!("point {p} to {q}"), B, |a, b| [point(a, p), point(b, q)], |_| vec![place(A, p), place(B, q)]));
    }
    assert_none(wrong);
}

#[test]
fn between_two_whole_shapes_the_line_is_one_leg_between_the_sides_that_face_along_the_flow() {
    assert_none(on_each_tree("whole shapes", B, |a, b| [json!({"id": a}), json!({"id": b})], |direction| facing(direction).to_vec()));
}

/// Of two boxes that share a corner of themselves no style names the sides, and the leg goes between the ends all the same.
#[test]
fn between_two_shapes_that_overlap_the_line_is_one_leg() {
    let near = (A.0 + 0.75, A.1 - 0.5);
    for style in TREES {
        let mut s = tree(style);
        let (a, b) = (boxed(&mut s, A, SIZE), boxed(&mut s, near, SIZE));
        let line = joined(&mut s, json!({"id": a}), json!({"id": b}));
        assert_eq!(geometry(doc(&s), line).len(), 2, "style {}: {:?}", style.0, geometry(doc(&s), line));
    }
}

#[test]
fn a_line_with_one_end_on_a_shape_and_the_other_free_is_one_leg() {
    let at = (6.5, 7.5);
    let mut wrong = on_each_tree("from a point", B, |a, _| [point(a, BOTTOM), free(at)], |_| vec![place(A, BOTTOM), at]);
    wrong.extend(on_each_tree("to a point", B, |_, b| [free(at), point(b, LEFT)], |_| vec![at, place(B, LEFT)]));
    assert_none(wrong);
    for style in TREES {
        let mut s = tree(style);
        let a = boxed(&mut s, A, SIZE);
        let line = joined(&mut s, json!({"id": a}), free(at));
        assert_eq!(geometry(doc(&s), line).len(), 2, "from a whole shape, style {}", style.0);
    }
}

#[test]
fn a_style_of_the_lines_own_goes_before_the_pages_and_the_leg_goes_with_its_shape() {
    let mut s = drawing(json!({"style": "right_angle"}));
    let (a, b) = (boxed(&mut s, A, SIZE), boxed(&mut s, B, SIZE));
    let line = joined(&mut s, point(a, RIGHT), point(b, LEFT));
    let mut wrong = Vec::new();
    for (code, direction) in TREES {
        run(&mut s, "connector.style", json!({"ids": [line], "style": "tree", "direction": direction}));
        wrong.push(off(&format!("style {code}"), &mut s, line, &[place(A, RIGHT), place(B, LEFT)]));
    }
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.5, "dy": -1.0}));
    wrong.push(off("the second box moved", &mut s, line, &[place(A, RIGHT), place((B.0 + 0.5, B.1 - 1.0), LEFT)]));
    // The same by the cell alone.
    for (code, _) in TREES {
        run(&mut s, "connector.style", json!({"ids": [line], "style": "right_angle"}));
        run(&mut s, "sheet.set_cell", json!({"id": line, "cell": "ShapeRouteStyle", "formula": code.to_string()}));
        run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.25, "dy": 0.0}));
        run(&mut s, "shape.move", json!({"ids": [b], "dx": -0.25, "dy": 0.0}));
        wrong.push(off(&format!("the cell {code}, and the box moved"), &mut s, line, &[place(A, RIGHT), place((B.0 + 0.5, B.1 - 1.0), LEFT)]));
    }
    let (from, to) = (place(A, RIGHT), place((B.0 + 0.5, B.1 - 1.0), LEFT));
    run(&mut s, "connector.style", json!({"ids": [line], "style": "right_angle"}));
    wrong.push(off("a right angle again", &mut s, line, &[from, (5.1875, from.1), (5.1875, to.1), to]));
    assert_none(wrong);
}

// ---- what has corners ----

#[test]
fn a_line_between_two_free_places_runs_along_its_longer_way_and_turns_half_way() {
    let (from, beside, below) = ((3.0, 8.0), (6.0, 7.0), (4.0, 5.0));
    let mut wrong =
        on_each_tree("two free places beside each other", B, |_, _| [free(from), free(beside)], |_| vec![from, (4.5, 8.0), (4.5, 7.0), beside]);
    wrong.extend(on_each_tree("two free places over each other", B, |_, _| [free(from), free(below)], |_| vec![from, (3.0, 6.5), (4.0, 6.5), below]));
    assert_none(wrong);
}

/// Out of the bottom, round the right side, and in at the top, half the space between shapes off each.
#[test]
fn a_line_from_a_shape_to_itself_goes_round_it() {
    let round = [place(A, BOTTOM), (4.5, 5.4375), (5.1875, 5.4375), (5.1875, 6.5625), (4.5, 6.5625), place(A, TOP)];
    assert_none(on_each_tree("a shape to itself", B, |a, _| [point(a, BOTTOM), point(a, TOP)], |_| round.to_vec()));
}

#[test]
fn a_line_with_a_shape_in_its_way_goes_round_it_at_right_angles() {
    for style in TREES {
        let mut s = tree(style);
        let (a, b) = (boxed(&mut s, A, SIZE), boxed(&mut s, B, SIZE));
        let wall = boxed(&mut s, (6.0, 4.75), (0.5, 0.5));
        run(&mut s, "shape.set_behavior", json!({"ids": [wall], "placement": "route_around"}));
        let line = joined(&mut s, point(a, RIGHT), point(b, LEFT));
        let path: Vec<P> = serde_json::from_value(run(&mut s, "connector.path", json!({"id": line}))["points"].clone()).unwrap();
        let is_square = path.windows(2).all(|leg| (leg[0].0 - leg[1].0).abs() < 1.0e-9 || (leg[0].1 - leg[1].1).abs() < 1.0e-9);
        assert!(path.len() > 2 && is_square, "style {}: {path:?}", style.0);
    }
}

#[test]
fn a_curve_of_a_tree_is_a_curve() {
    let mut s = drawing(json!({"style": "tree", "direction": "left_to_right", "appearance": "curved"}));
    let (a, b) = (boxed(&mut s, A, SIZE), boxed(&mut s, B, SIZE));
    let line = joined(&mut s, point(a, RIGHT), point(b, LEFT));
    let rows = geometry(doc(&s), line);
    assert!(rows.iter().any(|row| row.0 == "NURBSTo"), "{rows:?}");
}

/// A connector of an `.odg` drawing is LibreOffice's, which has no such style.
#[test]
fn a_line_of_an_odg_drawing_keeps_its_right_angles() {
    let dir = Dir::new();
    let file = dir.path("line.odg");
    let mut s = drawing(json!({"style": "right_angle"}));
    let (a, b) = (boxed(&mut s, A, SIZE), boxed(&mut s, B, SIZE));
    let line = joined(&mut s, point(a, RIGHT), point(b, LEFT));
    run(&mut s, "file.save_as", json!({"path": file}));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": file}));
    let page = doc(&s).pages.get(0).unwrap().id;
    run(&mut s, "sheet.set_cell", json!({"page": page, "cell": "RouteStyle", "formula": "8"}));
    run(&mut s, "connector.reset", json!({"ids": [line]}));
    let ([from, to], middle) = ([place(A, RIGHT), place(B, LEFT)], 6.0);
    assert_none([off("routed again", &mut s, line, &[from, (middle, from.1), (middle, to.1), to])]);
}
