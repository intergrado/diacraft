//! **Where a right-angle line turns**: the vectors, on a blank page and on a flowchart's, between two
//! connection points and between two whole shapes. `free_ends.rs` has the lines with a free end, `uml_relationship_routes.rs` those between points that face no way.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::flow_turns::{assert_none, drawing, joined, off, point};
use crate::draw::connect::connectors::connect_style::control_points_on_page;
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::stencil_box::stencil_box;

/// The connection points of the stencil's Rectangle, by number: each faces out of the middle of its side.
pub(super) const BOTTOM: u32 = 0;
pub(super) const RIGHT: u32 = 1;
pub(super) const TOP: u32 = 2;
pub(super) const LEFT: u32 = 3;

/// The middle and the size of the first box of most vectors.
pub(super) const A: P = (4.5, 6.0);
pub(super) const SIZE: P = (1.0, 0.75);

type P = (f64, f64);

/// A blank page: right angles, 0.375 in between shapes.
pub(super) fn blank() -> Value {
    json!({"style": "right_angle", "between_shapes": {"x": 0.375, "y": 0.375}, "connector_to_shape": {"x": 0.125, "y": 0.125}})
}

/// A flowchart's page that flows by `direction`, `avenue` between its shapes.
pub(super) fn flowing(direction: &str, avenue: f64) -> Value {
    json!({"style": "flowchart", "direction": direction, "between_shapes": {"x": avenue, "y": avenue}, "connector_to_shape": {"x": 0.125, "y": 0.125}})
}

/// The page of a new flowchart: it flows to the right, half an inch between its shapes.
pub(super) fn flowchart() -> Value {
    flowing("left_to_right", 0.5)
}

/// The page of a BPMN drawing.
fn bpmn() -> Value {
    flowing("left_to_right", 0.375)
}

/// A box with a connection point at the middle of each side, `size` wide and tall and with its middle at `at`.
pub(super) fn boxed(s: &mut Session, at: P, size: P) -> u32 {
    stencil_box(s, [[at.0 - size.0 / 2.0, at.1 - size.1 / 2.0], [at.0 + size.0 / 2.0, at.1 + size.1 / 2.0]])
}

/// What is wrong with the line on a page routed by `routing` from point `from` of a box at `a` to point `to` of one at `b`, each a middle and a size, that is to run along `want`.
fn between_points(what: &str, routing: Value, (a, from): ((P, P), u32), (b, to): ((P, P), u32), want: &[P]) -> Option<String> {
    let mut s = drawing(routing);
    let (first, second) = (boxed(&mut s, a.0, a.1), boxed(&mut s, b.0, b.1));
    let line = joined(&mut s, point(first, from), point(second, to));
    off(what, &mut s, line, want)
}

/// [`between_points`] from box A to a box of its size.
fn from_a(what: &str, routing: Value, from: u32, (b, to): (P, u32), want: &[P]) -> Option<String> {
    between_points(what, routing, ((A, SIZE), from), ((b, SIZE), to), want)
}

/// The points of a line from A's bottom point to the top point of a box at `b` whose middle leg is at `y`.
fn down_at(b: P, y: f64) -> [P; 4] {
    [(4.5, 5.625), (4.5, y), (b.0, y), (b.0, b.1 + 0.375)]
}

#[test]
fn a_level_line_turns_half_the_space_between_shapes_out_of_its_begin() {
    let b = (6.5, 4.5);
    let at = |x: f64| [(5.0, 6.0), (x, 6.0), (x, 4.5), (6.0, 4.5)];
    assert_none([
        from_a("a blank page", blank(), RIGHT, (b, LEFT), &at(5.1875)),
        from_a("a flowchart", flowchart(), RIGHT, (b, LEFT), &at(5.25)),
        from_a("a flowchart that flows down", flowing("top_to_bottom", 0.5), RIGHT, (b, LEFT), &at(5.25)),
        between_points(
            "a flowchart, drawn the other way",
            flowchart(),
            ((b, SIZE), LEFT),
            ((A, SIZE), RIGHT),
            &[(6.0, 4.5), (5.75, 4.5), (5.75, 6.0), (5.0, 6.0)],
        ),
    ]);
}

#[test]
fn an_upright_line_turns_near_its_end_where_the_boxes_nearly_meet_and_on_a_flowchart_wherever_they_do_not_overlap() {
    let mut wrong = Vec::new();
    for (b, plain, flow) in [((5.8, 4.5), 5.0625, 5.125), ((6.5, 4.5), 5.4375, 5.125), ((5.0, 4.5), 5.4375, 5.375), ((6.5, 4.75), 5.4375, 5.375)] {
        wrong.push(from_a(&format!("a blank page, the lower box at {b:?}"), blank(), BOTTOM, (b, TOP), &down_at(b, plain)));
        wrong.push(from_a(&format!("a flowchart, the lower box at {b:?}"), flowchart(), BOTTOM, (b, TOP), &down_at(b, flow)));
    }
    let up = [(6.5, 4.875), (6.5, 5.375), (4.5, 5.375), (4.5, 5.625)];
    wrong.push(between_points("a flowchart, drawn upward", flowchart(), (((6.5, 4.5), SIZE), TOP), ((A, SIZE), BOTTOM), &up));
    // A flowchart that flows down turns near the begin of every line.
    for direction in ["top_to_bottom", "bottom_to_top"] {
        for b in [(6.5, 4.5), (5.8, 4.5), (5.0, 4.5)] {
            let what = format!("{direction}, the lower box at {b:?}");
            wrong.push(from_a(&what, flowing(direction, 0.5), BOTTOM, (b, TOP), &down_at(b, 5.375)));
        }
    }
    assert_none(wrong);
}

#[test]
fn the_two_edges_go_by_the_shortest_side_of_the_boxes() {
    let spaced = |avenue: f64, node: f64| {
        let mut routing = blank();
        routing["between_shapes"] = json!({"x": avenue, "y": avenue});
        routing["connector_to_shape"] = json!({"x": node, "y": node});
        routing
    };
    let mut wrong = Vec::new();
    for node in [0.0625, 0.125, 0.25] {
        for (room, y) in [(-0.15, 5.4375), (-0.13, 5.0625), (0.0, 5.0625), (0.47, 5.0625), (0.49, 5.4375), (0.75, 5.4375)] {
            let b = (5.5 + room, 4.5);
            wrong.push(from_a(&format!("a blank page, {node} in to shapes, {room} in apart"), spaced(0.375, node), BOTTOM, (b, TOP), &down_at(b, y)));
        }
    }
    for (room, y) in [(0.30, 5.0), (0.36, 5.5)] {
        let b = (5.5 + room, 4.5);
        wrong.push(from_a(&format!("0.25 in between shapes, {room} in apart"), spaced(0.25, 0.0625), BOTTOM, (b, TOP), &down_at(b, y)));
    }
    for (room, y) in [(-0.15, 5.375), (-0.13, 5.125), (0.1, 5.125), (1.0, 5.125)] {
        let b = (5.5 + room, 4.5);
        wrong.push(from_a(&format!("a flowchart, {room} in apart"), flowchart(), BOTTOM, (b, TOP), &down_at(b, y)));
    }
    // Boxes 1 in wide and 1.5 in high; and one of them 0.75 in high, whose side then counts.
    for (room, height, y) in
        [(-0.22, 1.5, 5.0625), (-0.16, 1.5, 4.6875), (0.36, 1.5, 4.6875), (0.45, 1.5, 5.0625), (-0.13, 0.75, 4.6875), (-0.15, 0.75, 5.0625)]
    {
        let (tall, x) = ((1.0, 1.5), 5.5 + room);
        let second = ((x, 4.5 - height / 2.0), (1.0, height));
        let want = [(4.5, 5.25), (4.5, y), (x, y), (x, 4.5)];
        wrong.push(between_points(
            &format!("a box 1.5 in high and one of {height}, {room} in apart"),
            blank(),
            ((A, tall), BOTTOM),
            (second, TOP),
            &want,
        ));
    }
    assert_none(wrong);
}

#[test]
fn a_line_with_little_room_turns_at_half_the_distance_and_a_flowchart_goes_round() {
    assert_none([
        from_a("down 0.3 in, a blank page", blank(), BOTTOM, ((6.5, 4.95), TOP), &[(4.5, 5.625), (4.5, 5.53125), (6.5, 5.53125), (6.5, 5.325)]),
        from_a(
            "down 0.3 in, a flowchart",
            flowchart(),
            BOTTOM,
            ((6.5, 4.95), TOP),
            &[(4.5, 5.625), (4.5, 5.375), (5.25, 5.375), (5.25, 5.575), (6.5, 5.575), (6.5, 5.325)],
        ),
        from_a("across 0.3 in, a blank page", blank(), RIGHT, ((5.8, 4.5), LEFT), &[(5.0, 6.0), (5.09375, 6.0), (5.09375, 4.5), (5.3, 4.5)]),
        from_a(
            "across 0.3 in, a flowchart",
            flowchart(),
            RIGHT,
            ((5.8, 4.5), LEFT),
            &[(5.0, 6.0), (5.25, 6.0), (5.25, 5.125), (5.05, 5.125), (5.05, 4.5), (5.3, 4.5)],
        ),
        // 0.35 in from point to point on a BPMN page, and the tasks overlapping a little up and down.
        between_points(
            "across 0.35 in, a BPMN page",
            bpmn(),
            (((2.5, 5.0), SIZE), RIGHT),
            (((3.85, 4.75), SIZE), LEFT),
            &[(3.0, 5.0), (3.1875, 5.0), (3.1875, 4.75), (3.35, 4.75)],
        ),
    ]);
}

#[test]
fn a_line_whose_end_lies_behind_goes_round_half_the_space_between_shapes_off_both() {
    let level = |x0: f64, y: f64, x1: f64| [(5.0, 6.0), (x0, 6.0), (x0, y), (x1, y), (x1, 4.5), (2.0, 4.5)];
    let upright = |y0: f64, x: f64, y1: f64| [(4.5, 5.625), (4.5, y0), (x, y0), (x, y1), (6.5, y1), (6.5, 5.875)];
    assert_none([
        from_a("to the left, a blank page", blank(), RIGHT, ((2.5, 4.5), LEFT), &level(5.1875, 5.0625, 1.8125)),
        from_a("to the left, a flowchart", flowchart(), RIGHT, ((2.5, 4.5), LEFT), &level(5.25, 5.125, 1.75)),
        from_a("up, a blank page", blank(), BOTTOM, ((6.5, 5.5), TOP), &upright(5.4375, 5.1875, 6.0625)),
        from_a("up, a flowchart", flowchart(), BOTTOM, ((6.5, 5.5), TOP), &upright(5.375, 5.25, 6.125)),
        // The boxes overlap and neither point lies in the other box.
        between_points(
            "overlapping boxes",
            bpmn(),
            (((4.4, 3.9), (1.0, 0.9)), RIGHT),
            (((5.0, 4.5), (0.5, 0.5)), LEFT),
            &[(4.9, 3.9), (5.4375, 3.9), (5.4375, 4.9375), (4.5625, 4.9375), (4.5625, 4.5), (4.75, 4.5)],
        ),
    ]);
}

#[test]
fn a_line_whose_end_lies_in_the_other_shape_goes_straight_back() {
    let begin = (((4.85, 4.65), (1.0, 0.9)), RIGHT);
    assert_none([
        between_points(
            "0.25 in higher",
            bpmn(),
            begin,
            (((5.65, 4.9), (1.0, 0.9)), LEFT),
            &[(5.35, 4.65), (4.9625, 4.65), (4.9625, 4.9), (5.15, 4.9)],
        ),
        between_points("level", bpmn(), begin, (((5.65, 4.65), (1.0, 0.9)), LEFT), &[(5.35, 4.65), (5.15, 4.65)]),
    ]);
}

#[test]
fn a_line_between_the_wholes_of_two_shapes_turns_as_one_between_their_points() {
    let whole = |what: &str, routing: Value, b: P, want: &[P]| {
        let mut s = drawing(routing);
        let (first, second) = (boxed(&mut s, (2.0, 5.0), (1.5, 1.0)), boxed(&mut s, b, (1.5, 1.0)));
        let line = joined(&mut s, json!({"id": first}), json!({"id": second}));
        off(what, &mut s, line, want)
    };
    assert_none([
        whole("side by side, a blank page", blank(), (5.0, 5.1), &[(2.75, 5.0), (2.9375, 5.0), (2.9375, 5.1), (4.25, 5.1)]),
        whole("side by side, a flowchart", flowchart(), (5.0, 5.1), &[(2.75, 5.0), (3.0, 5.0), (3.0, 5.1), (4.25, 5.1)]),
        whole("on a slant, a blank page", blank(), (5.0, 6.0), &[(2.75, 5.0), (5.0, 5.0), (5.0, 5.5)]),
        whole("on a slant, a flowchart", flowchart(), (5.0, 6.0), &[(2.75, 5.0), (3.0, 5.0), (3.0, 6.0), (4.25, 6.0)]),
    ]);
}

#[test]
fn a_short_line_between_the_wholes_of_two_shapes_halves_its_turn_until_it_fits() {
    // Two boxes 1 by 0.6 in with no connection point, the second 0.3 in to the right of the first and under it.
    let under = |style: &str, avenue: f64, dy: f64, y: f64| {
        let mut routing = json!({"style": style, "direction": "top_to_bottom", "between_shapes": {"x": avenue, "y": avenue}});
        routing["connector_to_shape"] = json!({"x": 0.125, "y": 0.125});
        let mut s = drawing(routing);
        let [a, b] = [(4.0, 6.0), (4.3, 6.0 - dy)].map(|at| {
            let corners = [[at.0 - 0.5, at.1 - 0.3], [at.0 + 0.5, at.1 + 0.3]];
            id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": corners})))
        });
        let line = joined(&mut s, json!({"id": a}), json!({"id": b}));
        let end = 6.0 - dy + 0.3;
        off(&format!("{style}, {avenue} in between shapes, {dy} in lower"), &mut s, line, &[(4.0, 5.7), (4.0, y), (4.3, y), (4.3, end)])
    };
    assert_none([
        under("flowchart", 0.375, 0.82, 5.60625),
        under("org_chart", 0.375, 0.82, 5.57375),
        under("simple", 0.375, 0.82, 5.59),
        under("flowchart", 0.75, 1.2, 5.325),
        under("org_chart", 0.75, 1.2, 5.475),
        under("flowchart", 0.75, 1.1, 5.5125),
        under("org_chart", 0.75, 1.1, 5.3875),
    ]);
}

#[test]
fn an_organization_charts_line_between_two_points_turns_near_its_end_along_the_flow() {
    let chart = |direction: &str| json!({"style": "org_chart", "direction": direction, "between_shapes": {"x": 0.375, "y": 0.375}});
    let b = (6.5, 4.5);
    assert_none([
        from_a("down, along the flow", chart("top_to_bottom"), BOTTOM, (b, TOP), &down_at(b, 5.0625)),
        from_a("down, beside the flow", chart("left_to_right"), BOTTOM, (b, TOP), &down_at(b, 5.4375)),
        from_a("across, along the flow", chart("left_to_right"), RIGHT, (b, LEFT), &[(5.0, 6.0), (5.8125, 6.0), (5.8125, 4.5), (6.0, 4.5)]),
        from_a("across, beside the flow", chart("top_to_bottom"), RIGHT, (b, LEFT), &[(5.0, 6.0), (5.1875, 6.0), (5.1875, 4.5), (6.0, 4.5)]),
    ]);
}

#[test]
fn a_connector_from_a_shape_to_itself_goes_round_it_and_not_through() {
    let mut s = drawing(blank());
    let id = boxed(&mut s, A, SIZE);
    let line = joined(&mut s, point(id, RIGHT), point(id, LEFT));
    assert_none([off(
        "from right to left",
        &mut s,
        line,
        &[(5.0, 6.0), (5.1875, 6.0), (5.1875, 6.5625), (3.8125, 6.5625), (3.8125, 6.0), (4.0, 6.0)],
    )]);
}

#[test]
fn a_curve_is_drawn_along_the_legs_of_the_right_angle_line_of_its_style() {
    // The control points of the curve between its two ends stand on the upright leg: its two corners, and the middle of a leg much longer than the one beside it.
    let between = |mut routing: Value| {
        routing["appearance"] = json!("curved");
        let mut s = drawing(routing);
        let (first, second) = (boxed(&mut s, A, SIZE), boxed(&mut s, (6.5, 4.5), SIZE));
        let line = joined(&mut s, point(first, RIGHT), point(second, LEFT));
        let control = control_points_on_page(doc(&s), line);
        control[1..control.len() - 1].to_vec()
    };
    let simple = json!({"style": "simple", "direction": "left_to_right"});
    for (what, routing, x) in [("a blank page", blank(), 5.1875), ("a flowchart", flowchart(), 5.25), ("a simple style", simple, 5.5)] {
        let on_leg = between(routing);
        let ends = [on_leg.first(), on_leg.last()].map(|p| p.map_or(0.0, |p| p.1));
        assert!(on_leg.iter().all(|p| (p.0 - x).abs() < 1.0e-6), "{what}: {on_leg:?}, want x {x}");
        assert!((ends[0] - 6.0).abs() < 1.0e-6 && (ends[1] - 4.5).abs() < 1.0e-6, "{what}: {on_leg:?}");
    }
}

#[test]
fn a_short_line_that_shares_no_stretch_keeps_its_turn_before_the_end_between_two_whole_shapes() {
    // Boxes 1 by 0.6 in with no connection point, the second 0.28 in lower than the first and 0.5 in beside it.
    let wrong = ["flowchart", "org_chart"].map(|style| {
        let mut routing = blank();
        routing["style"] = json!(style);
        routing["direction"] = json!("top_to_bottom");
        let mut s = drawing(routing);
        let [a, b] = [(4.0, 6.0), (5.5, 5.12)].map(|at| {
            let corners = [[at.0 - 0.5, at.1 - 0.3], [at.0 + 0.5, at.1 + 0.3]];
            id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": corners})))
        });
        let line = joined(&mut s, json!({"id": a}), json!({"id": b}));
        off(style, &mut s, line, &[(4.0, 5.7), (4.0, 5.6075), (5.5, 5.6075), (5.5, 5.42)])
    });
    assert_none(wrong);
}
