//! Two shapes side by side or one over the other of which at least one has connection points: which sides the line between them joins, from where on it turns once, and how it steps back before a
//! leg that would be too short (vectors). `short_stretch.rs` has two shapes with no point.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, check_session, run};

const NEAR: f64 = 0.001;

/// The first shape's middle.
const FIRST: P = (5.0, 5.0);

type P = (f64, f64);

/// A blank US page of right angles with `between` inches between shapes and `node` from connector to shape.
fn page(between: f64, node: f64) -> Session {
    let mut s = blank_session();
    let pair = |v: f64| json!({"x": v, "y": v});
    run(
        &mut s,
        "page.set_routing",
        json!({"style": "right_angle", "between_shapes": pair(between), "connector_to_shape": pair(node), "split": false}),
    );
    s
}

/// The page of a flowchart that flows `direction`.
fn flowchart(direction: &str) -> Session {
    let mut s = page(0.375, 0.125);
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": direction}));
    s
}

/// The stencil's `master`, `size` wide and tall, with its middle at `at`, holding `flags` in its `ShapeFixedCode`.
fn put(s: &mut Session, master: &str, at: P, size: P, flags: u8) -> u32 {
    let id = drop_shape(s, master, at.0, at.1);
    run(s, "shape.resize", json!({"id": id, "x": at.0 - size.0 / 2.0, "y": at.1 - size.1 / 2.0, "width": size.0, "height": size.1}));
    run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "ShapeFixedCode", "formula": flags.to_string()}));
    id
}

fn joined(s: &mut Session, from: u32, to: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}})))
}

#[track_caller]
fn assert_runs(s: &Session, line: u32, want: &[P], what: &str) {
    let got = route(doc(s), line);
    let same = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR);
    assert!(same, "{what}: the line is {got:?}, want {want:?}");
    assert_eq!(check_session(s), Ok(()), "{what}");
}

/// The line between two Process shapes of `size` on page `s`, the first at [`FIRST`] and the second `by` from it.
fn processes(s: &mut Session, by: P, size: P) -> Vec<P> {
    let second = (FIRST.0 + by.0, FIRST.1 + by.1);
    let (a, b) = (put(s, "process", FIRST, size, 0), put(s, "process", second, size, 0));
    let line = joined(s, a, b);
    let path = route(doc(s), line);
    assert_eq!(check_session(s), Ok(()), "{size:?} moved by {by:?}");
    run(s, "shape.delete", json!({"page": 1, "ids": [line, a, b]}));
    path
}

#[test]
fn two_shapes_with_points_are_joined_by_a_z_and_then_by_one_corner() {
    let mut s = page(0.375, 0.125);
    for (by, want) in [
        ((2.0, 0.45), vec![(5.5, 5.0), (5.6875, 5.0), (5.6875, 5.45), (6.5, 5.45)]),
        ((2.0, 0.5), vec![(5.5, 5.0), (7.0, 5.0), (7.0, 5.125)]),
        ((-2.0, 0.5), vec![(5.0, 5.375), (5.0, 5.5), (3.5, 5.5)]),
        ((-2.0, -0.5), vec![(4.5, 5.0), (3.0, 5.0), (3.0, 4.875)]),
        ((-2.0, 0.85), vec![(4.5, 5.0), (3.0, 5.0), (3.0, 5.475)]),
        ((-2.0, -1.5), vec![(5.0, 4.625), (5.0, 3.5), (3.5, 3.5)]),
    ] {
        let got = processes(&mut s, by, (1.0, 0.75));
        let same = got.len() == want.len() && got.iter().zip(&want).all(|(a, b)| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR);
        assert!(same, "moved by {by:?}: the line is {got:?}, want {want:?}");
    }
}

#[test]
fn the_corner_begins_where_its_last_leg_is_long_enough_or_the_shared_stretch_too_short() {
    let small = (1.0, 0.75);
    for (between, node, size, is_beside, edge, corners) in [
        (0.375, 0.125, small, true, 0.5, 1),
        (0.375, 0.05, small, true, 0.425, 1),
        // The leg at the corner is 0.23 in long where the stretch is too short: the line steps back.
        (0.75, 0.25, small, true, 0.6, 3),
        (0.75, 0.125, small, true, 0.5, 1),
        (0.375, 0.125, (2.0, 1.5), true, 0.875, 1),
        (0.375, 0.125, (1.5, 1.0), true, 0.625, 1),
        (0.375, 0.125, small, false, 0.625, 1),
    ] {
        let mut s = page(between, node);
        for gap in [0.25, 1.0, 3.0] {
            for (shift, corners) in [(edge - 0.005, 2), (edge + 0.005, corners)] {
                let by = if is_beside { (size.0 + gap, shift) } else { (shift, size.1 + gap) };
                let path = processes(&mut s, by, size);
                assert_eq!(path.len() - 2, corners, "{size:?} by {by:?}, {between} between shapes and {node} to a shape: {path:?}");
            }
        }
    }
}

#[test]
fn which_sides_the_corner_joins_goes_by_where_the_second_shape_lies() {
    let mut s = page(0.375, 0.125);
    // The side of the box of 1 by 0.75 in at `at` that `p` stands on.
    let side = |at: P, p: P| match ((p.0 - at.0) / 0.5, (p.1 - at.1) / 0.375) {
        (x, y) if (x - 1.0).abs() < NEAR && y.abs() < NEAR => "right",
        (x, y) if (x + 1.0).abs() < NEAR && y.abs() < NEAR => "left",
        (x, y) if x.abs() < NEAR && (y - 1.0).abs() < NEAR => "top",
        (x, y) if x.abs() < NEAR && (y + 1.0).abs() < NEAR => "bottom",
        _ => "none",
    };
    let share = [(1.0, 1.0, "right", "bottom"), (1.0, -1.0, "right", "top"), (-1.0, 1.0, "top", "right"), (-1.0, -1.0, "left", "top")];
    let near = [(1.0, 1.0, "right", "bottom"), (1.0, -1.0, "right", "top"), (-1.0, 1.0, "left", "bottom"), (-1.0, -1.0, "left", "top")];
    let apart = [(1.0, 1.0, "top", "left"), (1.0, -1.0, "bottom", "left"), (-1.0, 1.0, "top", "right"), (-1.0, -1.0, "bottom", "right")];
    for (by, table) in [
        // Side by side, and one over the other.
        ((2.0, 0.55), share),
        ((0.7, 2.0), share),
        // The same, sharing less than a tenth of the shorter sides.
        ((2.0, 0.7), near),
        ((0.95, 2.0), apart),
        // 0.1 in apart up and down.
        ((2.0, 0.85), near),
        // 0.45 in apart up and down, and 0.5 in; then 0.45 in apart across, and 0.5 in.
        ((2.0, 1.2), near),
        ((2.0, 1.25), apart),
        ((1.45, 0.85), apart),
        ((1.5, 0.85), near),
        ((1.5, 2.0), apart),
    ] {
        for (right, up, begin, end) in table {
            let by = (by.0 * right, by.1 * up);
            let path = processes(&mut s, by, (1.0, 0.75));
            let got = (side(FIRST, path[0]), side((FIRST.0 + by.0, FIRST.1 + by.1), path[path.len() - 1]));
            assert_eq!((got, path.len()), ((begin, end), 3), "moved by {by:?}: {path:?}");
        }
    }
}

#[test]
fn the_page_and_the_size_of_the_shapes_say_from_where_on_a_line_between_shapes_apart_goes_up_first() {
    for (average, size, limit) in [(0.25, (1.0, 0.75), 0.475), (0.5, (1.0, 0.75), 0.725), (0.25, (2.0, 1.5), 0.325)] {
        let mut s = page(0.375, 0.125);
        run(&mut s, "page.set_routing", json!({"shape_size": {"x": average, "y": average}}));
        for (clear, goes_up) in [(limit - 0.005, false), (limit + 0.005, true)] {
            let path = processes(&mut s, (size.0 + 1.0, size.1 + clear), size);
            let is_up = (path[0].0 - path[1].0).abs() < NEAR;
            assert_eq!((path.len(), is_up), (3, goes_up), "shapes of {size:?} on a page for shapes of {average}, {clear} in apart: {path:?}");
        }
    }
}

/// A page drawn to a scale that holds no average shape size has the usual one on paper, so the limit stands where it does at 1 to 1.
#[test]
fn a_page_drawn_to_a_scale_has_the_same_limit_on_paper() {
    for units in [0.05, 1.0, 48.0] {
        let mut s = page(0.375, 0.125);
        run(&mut s, "page.scale", json!({"paper": 1, "drawing": units, "paper_unit": "in", "drawing_unit": "in"}));
        for (clear, goes_up) in [(0.47, false), (0.48, true)] {
            let mut boxed =
                |(x, y): P| id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, y], [x + 1.0, y + 0.75]]})));
            let (a, b) = (boxed((2.0, 3.0)), boxed((4.0, 3.75 + clear)));
            let line = joined(&mut s, a, b);
            let points = run(&mut s, "connector.path", json!({"page": 1, "id": line}))["points"].clone();
            let at = |i: usize| points[i][0].as_f64().unwrap();
            assert_eq!((at(0) - at(1)).abs() < NEAR, goes_up, "at 1 to {units}, {clear} in apart: {points}");
            run(&mut s, "shape.delete", json!({"ids": [a, b, line]}));
        }
    }
}

#[test]
fn a_corner_whose_leg_would_be_too_short_steps_back_and_goes_round_the_edge_of_the_other_box() {
    // Two BPMN Tasks whose points stand at quarters of the sides: the nearest one is 0.0385 in under the foot of the second Task.
    let task = (1.0, 0.75);
    let mut s = page(0.375, 0.125);
    let (a, b) = (put(&mut s, "bpmn.task", (3.0, 5.0), task, 0), put(&mut s, "bpmn.task", (5.0, 5.601), task, 0));
    let line = joined(&mut s, a, b);
    assert_runs(&s, line, &[(3.5, 5.1875), (4.3125, 5.1875), (4.3125, 5.0385), (4.75, 5.0385), (4.75, 5.226)], "between two Tasks");
    // A Task and a Gateway, below and above; and the mirror image, where the first leg is the short one.
    for (task_at, up) in [((3.0, 6.5), -1.0), ((3.0, 5.25), 1.0)] {
        let mut s = page(0.375, 0.125);
        let (a, b) = (put(&mut s, "bpmn.task", task_at, task, 0), put(&mut s, "bpmn.gateway", (4.5, 5.875), task, 0));
        let line = joined(&mut s, a, b);
        let (level, beyond, tip) = (5.875 - up * 0.4375, 5.875 - up * 0.5625, 5.875 - up * 0.375);
        assert_runs(&s, line, &[(3.5, level), (3.8125, level), (3.8125, beyond), (4.5, beyond), (4.5, tip)], "from a Task to a Gateway");
    }
    let mut s = page(0.375, 0.125);
    let (a, b) = (put(&mut s, "bpmn.task", (3.0, 5.0), task, 0), put(&mut s, "bpmn.task", (4.25, 5.601), task, 0));
    let line = joined(&mut s, a, b);
    let want = [(3.25, 5.375), (3.25, 5.5625), (3.625, 5.5625), (3.625, 5.4135), (3.75, 5.4135)];
    assert_runs(&s, line, &want, "between two Tasks 0.25 in apart, up first");
}

#[test]
fn an_end_on_a_shape_whose_points_do_not_count_slides_to_the_point_of_the_other() {
    let task = (1.0, 0.75);
    for (gateway, want, from_the_gateway) in [
        ((5.0, 5.25), vec![(3.5, 5.25), (4.5, 5.25)], vec![(4.5, 5.25), (3.5, 5.25)]),
        // Past the edge of the Task: by the sides of two shapes with points, whichever begins.
        ((5.0, 5.5), vec![(3.5, 4.875), (5.0, 4.875), (5.0, 5.125)], vec![(4.5, 5.5), (3.0, 5.5), (3.0, 5.375)]),
        ((5.0, 4.5), vec![(3.5, 5.125), (5.0, 5.125), (5.0, 4.875)], vec![(5.0, 4.875), (5.0, 5.125), (3.5, 5.125)]),
        ((3.4, 3.0), vec![(3.4, 4.625), (3.4, 3.375)], vec![(3.4, 3.375), (3.4, 4.625)]),
        // At the edge of the Task: where its round corner, of 0.1 in, begins.
        ((3.5, 3.0), vec![(3.5, 4.725), (3.5, 3.375)], vec![(3.5, 3.375), (3.5, 4.725)]),
        // Past the edge by 0.05 in, less than from connector to shape: across the page first where the leg at the corner is as long as that, and else up or down first.
        ((3.55, 2.95), vec![(2.775, 4.625), (2.775, 2.95), (3.05, 2.95)], vec![(3.05, 2.95), (2.775, 2.95), (2.775, 4.625)]),
    ] {
        let mut s = page(0.375, 0.125);
        let (a, b) = (put(&mut s, "bpmn.task", (3.0, 5.0), task, 32), put(&mut s, "bpmn.gateway", gateway, task, 0));
        let there = joined(&mut s, a, b);
        assert_runs(&s, there, &want, &format!("to a Gateway at {gateway:?}"));
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [there]}));
        let back = joined(&mut s, b, a);
        assert_runs(&s, back, &from_the_gateway, &format!("from a Gateway at {gateway:?}"));
    }
}

#[test]
fn on_a_page_with_a_flowchart_style_an_end_slides_to_a_point_and_keeps_the_middle_past_it() {
    let task = (1.0, 0.75);
    for direction in ["top_to_bottom", "left_to_right"] {
        let z = |up: f64| vec![(3.5, 5.0), (3.6875, 5.0), (3.6875, up), (4.5, up)];
        // Across the flow it slides, as long as the point stands on its side.
        let level = if direction == "top_to_bottom" { vec![(3.5, 5.25), (4.5, 5.25)] } else { z(5.25) };
        for (gateway, corners) in [((5.0, 5.25), level), ((5.0, 5.5), z(5.5))] {
            let mut s = flowchart(direction);
            let (a, b) = (put(&mut s, "bpmn.task", (3.0, 5.0), task, 32), put(&mut s, "bpmn.gateway", gateway, task, 0));
            let line = joined(&mut s, a, b);
            assert_runs(&s, line, &corners, &format!("flowing {direction}, to a Gateway at {gateway:?}"));
        }
    }
}

#[test]
fn a_page_with_a_flowchart_style_slides_the_ends_across_its_flow_alone() {
    let task = (1.0, 0.75);
    for (direction, flags, second, want) in [
        ("left_to_right", 32, (5.0, 5.25), vec![(3.5, 5.0), (3.6875, 5.0), (3.6875, 5.25), (4.5, 5.25)]),
        ("left_to_right", 32, (5.0, 5.65), vec![(3.5, 5.0), (3.6875, 5.0), (3.6875, 5.65), (4.5, 5.65)]),
        ("left_to_right", 32, (3.5, 3.0), vec![(3.25, 4.625), (3.25, 3.375)]),
        ("left_to_right", 32, (3.9, 3.0), vec![(3.5, 5.0), (3.9, 5.0), (3.9, 3.375)]),
        ("top_to_bottom", 32, (5.0, 5.25), vec![(3.5, 5.125), (4.5, 5.125)]),
        ("top_to_bottom", 32, (5.0, 5.65), vec![(3.0, 5.375), (3.0, 5.65), (4.5, 5.65)]),
        // With points: a Z between the facing sides, and one bend past the limit.
        ("left_to_right", 0, (5.0, 5.85), vec![(3.5, 5.0), (3.6875, 5.0), (3.6875, 5.85), (4.5, 5.85)]),
        ("top_to_bottom", 0, (5.0, 5.55), vec![(3.5, 5.0), (3.6875, 5.0), (3.6875, 5.55), (4.5, 5.55)]),
        ("top_to_bottom", 0, (5.0, 5.65), vec![(3.0, 5.375), (3.0, 5.65), (4.5, 5.65)]),
        ("top_to_bottom", 0, (5.0, 5.85), vec![(3.0, 5.375), (3.0, 5.85), (4.5, 5.85)]),
        // The limit of the last leg does not count here: the Z goes on to the tenth.
        ("top_to_bottom", 0, (5.0, 5.6), vec![(3.5, 5.0), (3.6875, 5.0), (3.6875, 5.6), (4.5, 5.6)]),
        ("left_to_right", 0, (3.9, 7.0), vec![(3.5, 5.0), (3.9, 5.0), (3.9, 6.625)]),
        // Apart along the flow by 0.25 in, twice the least leg, and by more.
        ("top_to_bottom", 0, (5.0, 6.0), vec![(3.0, 5.375), (3.0, 6.0), (4.5, 6.0)]),
        ("top_to_bottom", 0, (5.0, 6.5), vec![(3.0, 5.375), (3.0, 5.5625), (5.0, 5.5625), (5.0, 6.125)]),
    ] {
        let mut s = flowchart(direction);
        let (a, b) = (put(&mut s, "process", (3.0, 5.0), task, flags), put(&mut s, "process", second, task, flags));
        let line = joined(&mut s, a, b);
        assert_runs(&s, line, &want, &format!("flowing {direction}, flags {flags}, the second at {second:?}"));
    }
    for second in [(3.5, 3.0), (3.9, 3.0)] {
        let mut s = flowchart("top_to_bottom");
        let (a, b) = (put(&mut s, "process", (3.0, 5.0), task, 32), put(&mut s, "process", second, task, 32));
        let line = joined(&mut s, a, b);
        let path = route(doc(&s), line);
        let ends = [path[0], path[path.len() - 1]];
        let near = |a: P, b: P| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR;
        let are_middles = near(ends[0], (3.0, 4.625)) && near(ends[1], (second.0, 3.375));
        assert!(path.len() == 4 && are_middles, "along the flow the ends keep the middles of the sides: {path:?}");
    }
}
