//! **Where a line between two connection points turns on a flowchart's page**: its middle leg stands half the page's space between shapes out of one of its two ends, and
//! not half way between them. A line turns near its begin, but for one that runs up or down on a flow to the right or to the left: that turns near its end, unless the two boxes overlap
//! along the leg by more than a little. `turns.rs` has the vectors of the rule, on every page.
//!
//! A line of a drawing opened keeps the leg it had until it is routed again.

use diacraft_engine::Session;
use diacraft_opc::{Limits, Package, PackageWriter};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_style::page_cell;
use crate::draw::connect::connectors::connect_whole::reopened;
use crate::draw::shapes::edit::{doc, drop_shape, geometry, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{check_session, run};

/// The connection points of a Process, by number: each faces out of its side.
const LEFT: u32 = 0;
const RIGHT: u32 = 1;
const BOTTOM: u32 = 2;
const TOP: u32 = 3;

/// The part of a saved package that holds the pages' own cells.
const PAGES: &str = "pages/pages.xml";

/// The middles of the two Processes most tests join, 1 by 0.75 in each: the second to the right of the first and a little lower.
const A: P = (2.5, 5.0);
const B: P = (6.5, 4.0);

type P = (f64, f64);

/// A blank US drawing whose page keeps its size and is routed by `routing`; a shape dropped on a line does not split it.
pub(super) fn drawing(routing: Value) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "page.auto_size", json!({"on": false}));
    route_by(&mut s, routing);
    s
}

fn route_by(s: &mut Session, mut routing: Value) {
    routing["split"] = json!(false);
    run(s, "page.set_routing", routing);
}

/// A flowchart that flows by `direction`, `x` and `y` in between its shapes.
fn flowchart(direction: &str, (x, y): P) -> Value {
    json!({"style": "flowchart", "direction": direction, "between_shapes": {"x": x, "y": y}})
}

/// Two shapes of `master` with their middles at `a` and `b`.
fn two(s: &mut Session, master: &str, a: P, b: P) -> [u32; 2] {
    [a, b].map(|at| drop_shape(s, master, at.0, at.1))
}

/// A connector between two ends, each as `connector.add` takes it.
pub(super) fn joined(s: &mut Session, from: Value, to: Value) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": from, "to": to})))
}

/// The end of a connector on point `index` of shape `id`.
pub(super) fn point(id: u32, index: u32) -> Value {
    json!({"id": id, "point": index})
}

/// Processes at `a` and `b` on a page routed by `routing`, and a connector from point `from` of the first to point `to` of the second.
fn pair(routing: Value, (a, from): (P, u32), (b, to): (P, u32)) -> (Session, [u32; 3]) {
    let mut s = drawing(routing);
    let [first, second] = two(&mut s, "process", a, b);
    let line = joined(&mut s, point(first, from), point(second, to));
    (s, [first, second, line])
}

/// The corners of connector `id`, in inches on paper.
fn path(s: &mut Session, id: u32) -> Vec<P> {
    serde_json::from_value(run(s, "connector.path", json!({"id": id}))["points"].clone()).unwrap()
}

/// The three legs from `begin` to `end` whose middle one is upright, at `x`.
fn upright_at(begin: P, x: f64, end: P) -> Vec<P> {
    vec![begin, (x, begin.1), (x, end.1), end]
}

/// The three legs from `begin` to `end` whose middle one is level, at `y`.
fn level_at(begin: P, y: f64, end: P) -> Vec<P> {
    vec![begin, (begin.0, y), (end.0, y), end]
}

/// What is wrong where connector `id` does not run along `want`, corner by corner.
pub(super) fn off(what: &str, s: &mut Session, id: u32, want: &[P]) -> Option<String> {
    let got = path(s, id);
    assert_eq!(check_session(s), Ok(()), "{what}");
    let same = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6);
    (!same).then(|| format!("{what}: the line is {got:?}, want {want:?}"))
}

/// Asserts that nothing is wrong, and says all that is.
#[track_caller]
pub(super) fn assert_none(wrong: impl IntoIterator<Item = Option<String>>) {
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- where the leg stands ----

#[test]
fn a_line_that_runs_along_the_flow_turns_close_behind_its_begin() {
    let (right, left) = ((3.0, 5.0), (6.0, 4.0));
    let mut wrong = Vec::new();
    for direction in ["left_to_right", "right_to_left"] {
        let (mut s, [.., line]) = pair(flowchart(direction, (0.375, 0.375)), (A, RIGHT), (B, LEFT));
        wrong.push(off(direction, &mut s, line, &upright_at(right, 3.1875, left)));
    }
    let (mut s, [.., line]) = pair(flowchart("left_to_right", (0.375, 0.375)), (B, LEFT), (A, RIGHT));
    wrong.push(off("drawn the other way", &mut s, line, &upright_at(left, 5.8125, right)));
    // An upright leg asks for the space from left to right.
    let (mut s, [.., line]) = pair(flowchart("left_to_right", (1.0, 0.5)), (A, RIGHT), (B, LEFT));
    wrong.push(off("1 in between shapes across", &mut s, line, &upright_at(right, 3.5, left)));
    // However far apart the two boxes stand along the leg.
    for y in [2.5, 3.5, 4.5, 6.5] {
        let (mut s, [.., line]) = pair(flowchart("left_to_right", (0.375, 0.375)), (A, RIGHT), ((6.5, y), LEFT));
        wrong.push(off(&format!("the second box at y {y}"), &mut s, line, &upright_at(right, 3.1875, (6.0, y))));
    }
    let (mut s, [.., line]) = pair(json!({"style": "right_angle"}), (A, RIGHT), (B, LEFT));
    run(&mut s, "connector.style", json!({"ids": [line], "style": "flowchart", "direction": "left_to_right"}));
    wrong.push(off("a flowchart's line on a right-angle page", &mut s, line, &upright_at(right, 3.1875, left)));
    assert_none(wrong);
}

#[test]
fn an_upright_line_turns_near_its_end_unless_the_boxes_overlap_along_the_leg_or_the_flow_runs_up_or_down() {
    let mut wrong = Vec::new();
    // Down, on a flow to the right. The boxes are 1 in wide: 0.2 in of overlap, sides that just meet, and a quarter and half an inch between them.
    for (x, turn) in [(2.8, 5.375), (3.0, 4.125), (3.25, 4.125), (3.5, 4.125)] {
        let (mut s, [.., line]) = pair(flowchart("left_to_right", (1.0, 0.5)), ((2.0, 6.0), BOTTOM), ((x, 3.5), TOP));
        wrong.push(off(&format!("down, the lower box at x {x}"), &mut s, line, &level_at((2.0, 5.625), turn, (x, 3.875))));
    }
    let (mut s, [.., line]) = pair(flowchart("left_to_right", (0.5, 0.5)), ((3.9, 3.0), TOP), ((5.85, 6.5), BOTTOM));
    wrong.push(off("up", &mut s, line, &level_at((3.9, 3.375), 5.875, (5.85, 6.125))));
    // To the right, on a flow down or up: boxes 0.75 in tall, a quarter and three quarters of an inch apart, and 0.25 in of overlap.
    for direction in ["top_to_bottom", "bottom_to_top"] {
        for y in [4.0, 3.5, 4.5] {
            let (mut s, [.., line]) = pair(flowchart(direction, (0.375, 0.375)), (A, RIGHT), ((6.5, y), LEFT));
            wrong.push(off(&format!("{direction}, the second box at y {y}"), &mut s, line, &upright_at((3.0, 5.0), 3.1875, (6.0, y))));
        }
    }
    assert_none(wrong);
}

#[test]
fn boxes_that_overlap_a_little_along_the_leg_keep_it_near_the_begin() {
    // The first line runs along the flow. The second runs across it, between a box 1 in wide and one of 0.3125 in: 0.156 in of overlap, and 0.056, which is less than 3/16 of the smaller box.
    let after = |template: &str, moves: &[(u32, P)], line: u32, want: [P; 4]| {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"template": template, "units": "us"}));
        for (id, (dx, dy)) in moves {
            run(&mut s, "shape.move", json!({"page": 1, "ids": [id], "dx": dx, "dy": dy}));
        }
        off(template, &mut s, line, &want)
    };
    assert_none([
        after("bpmn_customer_complaint", &[(85, (0.5, -0.6))], 118, [(8.45, 4.65), (8.6375, 4.65), (8.6375, 4.05), (9.15, 4.05)]),
        after("bpmn_leave_request", &[(26, (0.5, -0.6)), (112, (0.0, -0.6))], 164, [(4.4, 3.45), (4.4, 3.2625), (3.9, 3.2625), (3.9, 1.85625)]),
        after("bpmn_leave_request", &[(26, (0.5, -0.6)), (112, (-0.1, -0.6))], 164, [(4.4, 3.45), (4.4, 2.04375), (3.8, 2.04375), (3.8, 1.85625)]),
    ]);
}

#[test]
fn a_line_with_room_for_little_more_than_the_turn_takes_the_whole_of_it() {
    // 0.35 and 0.375 in between the ends: the turn asks for 0.1875 in, and 0.125 in past it. The boxes overlap a little up and down.
    let wrong = [(3.35, 2.6875), (3.375, 2.6875)].map(|(x, turn)| {
        let (mut s, [.., line]) = pair(flowchart("left_to_right", (0.375, 0.375)), ((2.0, 5.0), RIGHT), ((x, 4.35), LEFT));
        off(&format!("the second box at x {x}"), &mut s, line, &upright_at((2.5, 5.0), turn, (x - 0.5, 4.35)))
    });
    assert_none(wrong);
}

#[test]
fn on_a_page_to_scale_the_turn_is_the_same_on_paper() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "page.auto_size", json!({"on": false}));
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 10, "drawing_unit": "in"}));
    route_by(&mut s, json!({"style": "flowchart", "direction": "left_to_right"}));
    let [a, b] = two(&mut s, "process", A, B);
    let line = joined(&mut s, point(a, RIGHT), point(b, LEFT));
    assert_none([off("1 to 10", &mut s, line, &upright_at((3.0, 5.0), 3.1875, (6.0, 4.0)))]);
}

// ---- what keeps its leg ----

#[test]
fn a_line_of_a_simple_style_from_point_to_point_turns_half_way_and_every_other_near_an_end() {
    let styles = [
        ("right_angle", None, 3.1875),
        ("org_chart", Some("left_to_right"), 5.8125),
        ("network", None, 3.1875),
        ("simple", Some("left_to_right"), 4.5),
        ("simple", Some("level_first"), 3.1875),
        ("simple", Some("upright_first"), 3.1875),
    ];
    let wrong = styles.map(|(style, direction, turn)| {
        let mut routing = json!({"style": style});
        if let Some(direction) = direction {
            routing["direction"] = json!(direction);
        }
        let (mut s, [.., line]) = pair(routing, (A, RIGHT), (B, LEFT));
        off(&format!("{style} {direction:?}"), &mut s, line, &upright_at((3.0, 5.0), turn, (6.0, 4.0)))
    });
    assert_none(wrong);
}

#[test]
fn on_a_flowchart_page_a_line_with_an_end_on_no_point_turns_near_its_begin_too() {
    let mut s = drawing(json!({"style": "flowchart", "direction": "left_to_right"}));
    let [a, b] = two(&mut s, "process", A, B);
    let (right, left) = ((3.0, 5.0), (6.0, 4.0));
    let cases = [
        ("both ends on whole shapes", json!({"id": a}), json!({"id": b}), upright_at(right, 3.1875, left)),
        ("from a whole shape to a point", json!({"id": a}), point(b, LEFT), upright_at(right, 3.1875, left)),
        ("from a point to a whole shape", point(a, RIGHT), json!({"id": b}), upright_at(right, 3.1875, left)),
        ("from a point to a free place", point(a, RIGHT), json!({"x": 5.5, "y": 3.0}), upright_at(right, 3.1875, (5.5, 3.0))),
    ];
    let wrong = cases.map(|(what, from, to, want)| {
        let line = joined(&mut s, from, to);
        let wrong = off(what, &mut s, line, &want);
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [line]}));
        wrong
    });
    assert_none(wrong);
}

#[test]
fn a_curve_from_point_to_point_is_the_same_on_a_flowchart_page_and_on_a_right_angle_one() {
    let [flow, square] = [json!({"style": "flowchart", "direction": "left_to_right"}), json!({"style": "right_angle"})].map(|mut routing| {
        routing["appearance"] = json!("curved");
        let (s, [.., line]) = pair(routing, (A, RIGHT), (B, LEFT));
        geometry(doc(&s), line)
    });
    assert!(flow.iter().any(|row| row.0 == "NURBSTo"), "a curve: {flow:?}");
    assert_eq!(flow, square);
}

#[test]
fn two_points_that_face_no_way_go_by_the_same_table() {
    // The corners of a Diamond, 1.5 by 1 in, by number: 0 is the bottom one, 2 the top one.
    let mut wrong = Vec::new();
    for (routing, far) in [(json!({"style": "flowchart", "direction": "left_to_right"}), 4.8125), (json!({"style": "right_angle"}), 3.6875)] {
        // Half an inch apart, past the upper edge that a right angle's line has, and 0.1 in.
        for (x, turn) in [(4.0, far), (3.6, 4.8125)] {
            let mut s = drawing(routing.clone());
            let [a, b] = two(&mut s, "diamond", (2.0, 3.0), (x, 5.5));
            let line = joined(&mut s, point(a, 2), point(b, 0));
            wrong.push(off(&format!("{routing}, the upper one at x {x}"), &mut s, line, &level_at((2.0, 3.5), turn, (x, 5.0))));
        }
    }
    assert_none(wrong);
}

// ---- a drawing opened ----

/// Writes the package at `path` again with the page's `RouteStyle` at `style`, and nothing else of it changed: a cell set in a session routes the lines that follow the page.
fn restyle_file(path: &str, style: u32) {
    let package = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    let mut zip = PackageWriter::new(package.content_types_bytes()).unwrap();
    for name in package.parts() {
        let mut part = package.part(name).unwrap().to_vec();
        if name.ends_with(PAGES) {
            let text = String::from_utf8(part).unwrap();
            let start = text.find("<Cell N=\"RouteStyle\" ").unwrap();
            let end = start + text[start..].find("/>").unwrap();
            part = format!("{}<Cell N=\"RouteStyle\" V=\"{style}\"{}", &text[..start], &text[end..]).into_bytes();
        }
        zip.add_with(name, &part, Some(false)).unwrap();
    }
    std::fs::write(path, zip.finish().unwrap()).unwrap();
}

/// Two Processes and a line from point to point made on a page of the simple style, saved, and opened from a file whose page is a flowchart's. The line's leg stands half way.
fn opened_with_a_leg_half_way() -> (Session, [u32; 3], Dir) {
    let (mut s, ids) = pair(json!({"style": "simple", "direction": "left_to_right"}), (A, RIGHT), (B, LEFT));
    let dir = Dir::new();
    let file = dir.path("half_way.vsdx");
    run(&mut s, "file.save_as", json!({"path": file}));
    restyle_file(&file, 6);
    let opened = reopened(&file);
    assert_eq!(page_cell(doc(&opened), "RouteStyle"), Some(6.0), "the page's style");
    (opened, ids, dir)
}

#[test]
fn a_drawing_opened_keeps_its_leg_half_way_until_the_line_is_routed_again() {
    let (mut s, [a, b, line], _dir) = opened_with_a_leg_half_way();
    let half_way = upright_at((3.0, 5.0), 4.5, (6.0, 4.0));
    let mut wrong = vec![off("opened", &mut s, line, &half_way)];
    let third = drop_shape(&mut s, "process", 4.5, 7.5);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [third], "dx": 0.5, "dy": 0.0}));
    wrong.push(off("another shape dropped and moved", &mut s, line, &half_way));
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Start"}));
    wrong.push(off("a text typed", &mut s, line, &half_way));
    run(&mut s, "shape.move", json!({"page": 1, "ids": [a, b], "dx": 0.5, "dy": 0.0}));
    wrong.push(off("both shapes moved together", &mut s, line, &upright_at((3.5, 5.0), 5.0, (6.5, 4.0))));
    assert_none(wrong);
}

#[test]
fn a_line_of_a_drawing_opened_turns_near_its_begin_once_it_is_routed_again() {
    let (mut moved, [_, b, line], _dir) = opened_with_a_leg_half_way();
    run(&mut moved, "shape.move", json!({"page": 1, "ids": [b], "dx": 0.5, "dy": 0.0}));
    let (mut reset, [.., again], _dir) = opened_with_a_leg_half_way();
    run(&mut reset, "connector.reset", json!({"ids": [again]}));
    assert_none([
        off("one shape moved", &mut moved, line, &upright_at((3.0, 5.0), 3.1875, (6.5, 4.0))),
        off("reset", &mut reset, again, &upright_at((3.0, 5.0), 3.1875, (6.0, 4.0))),
    ]);
}
