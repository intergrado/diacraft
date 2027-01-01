//! Which connection point of its side an end glued to a whole shape stands on (vector), and where it stands on a shape whose one point is in the middle of its
//! picture.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{check_session, run};

/// How far a corner may stand from where it was read, in inches.
const NEAR: f64 = 0.001;

type P = (f64, f64);

/// A blank US page of right angles, 0.375 in between shapes.
fn page() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "page.set_routing", json!({"style": "right_angle", "between_shapes": {"x": 0.375, "y": 0.375}, "split": false}));
    s
}

/// A shape of `master`, `size` wide and tall, with its middle at `at`.
fn sized(s: &mut Session, master: &str, at: P, size: P) -> u32 {
    let id = drop_shape(s, master, at.0, at.1);
    run(s, "shape.resize", json!({"id": id, "x": at.0 - size.0 / 2.0, "y": at.1 - size.1 / 2.0, "width": size.0, "height": size.1}));
    id
}

fn joined(s: &mut Session, from: Value, to: Value) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": from, "to": to})))
}

#[track_caller]
fn assert_runs(s: &Session, line: u32, want: &[P], what: &str) {
    let got = route(doc(s), line);
    let same = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR);
    assert!(same, "{what}: the line is {got:?}, want {want:?}");
    assert_eq!(check_session(s), Ok(()), "{what}");
}

#[test]
fn an_end_stands_on_the_point_of_its_side_that_makes_the_line_shortest() {
    // Two Rounded Rectangles 1.6 by 0.75 in, whose points stand at the middles of the sides and by the corners.
    let size = (1.6, 0.75);
    let mut s = page();
    let (p, q) = (sized(&mut s, "rounded_rectangle", (1.5, 2.9), size), sized(&mut s, "rounded_rectangle", (5.7, 3.9), size));
    let line = joined(&mut s, json!({"id": p}), json!({"id": q}));
    assert_runs(&s, line, &[(2.254, 3.229), (5.7, 3.229), (5.7, 3.525)], "from the point by the top right corner");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [p], "dx": 0.9, "dy": 2.85}));
    assert_runs(&s, line, &[(2.4, 5.375), (2.4, 4.229), (4.946, 4.229)], "to the point by the top left corner");
}

#[test]
fn a_shape_whose_one_point_is_in_the_middle_is_met_at_its_outline() {
    let mut s = page();
    let [a, b] = [(2.0, 4.0), (6.0, 4.3)].map(|(x, y)| drop_shape(&mut s, "network.router", x, y));
    let line = joined(&mut s, json!({"id": a}), json!({"id": b}));
    let path = route(doc(&s), line);
    assert_eq!(path.len(), 2, "one leg: {path:?}");
    assert!((path[0].1 - 4.15).abs() < NEAR && (path[1].1 - 4.15).abs() < NEAR, "through the middle of the stretch that the two share: {path:?}");
    assert!(path[0].0 > 2.2 && path[1].0 < 5.8, "from outline to outline, and not from middle to middle: {path:?}");
    // Beside a shape with points of its own the leg runs level from its point.
    let mut s = page();
    let (process, router) = (drop_shape(&mut s, "process", 2.0, 4.0), drop_shape(&mut s, "network.router", 6.0, 4.2));
    for (from, to, begins) in [(process, router, true), (router, process, false)] {
        let line = joined(&mut s, json!({"id": from}), json!({"id": to}));
        let path = route(doc(&s), line);
        let [at_process, at_router] = if begins { [path[0], path[path.len() - 1]] } else { [path[path.len() - 1], path[0]] };
        assert!(
            path.len() == 2 && (at_process.0 - 2.5).abs() < NEAR && (at_process.1 - 4.0).abs() < NEAR,
            "from the right point of the Process: {path:?}"
        );
        assert!((at_router.1 - 4.0).abs() < NEAR && at_router.0 > 5.0 && at_router.0 < 5.8, "level into the outline of the router: {path:?}");
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [line]}));
    }
}

/// The place of `at` on the shape of `size` centred at `middle`, as the share of the side it stands on: from the left on a level side, and from below on an upright one.
fn share(at: P, middle: P, size: P) -> f64 {
    let (across, up) = ((at.0 - middle.0) / size.0 + 0.5, (at.1 - middle.1) / size.1 + 0.5);
    if across.abs() < 0.01 || (across - 1.0).abs() < 0.01 { up } else { across }
}

/// Asserts that a line from a BPMN Task at (2, 4) to one at `second` has its ends at the shares `want` of the two sides.
#[track_caller]
fn assert_shares(second: P, want: (f64, f64)) {
    const TASK: P = (1.0, 0.75);
    let (mut s, first) = (page(), (2.0, 4.0));
    let [a, b] = [first, second].map(|(x, y)| {
        let id = drop_shape(&mut s, "bpmn.task", x, y);
        // The shape's points count, whatever its master says of them.
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "ShapeFixedCode", "formula": "0"}));
        id
    });
    let line = joined(&mut s, json!({"id": a}), json!({"id": b}));
    let path = route(doc(&s), line);
    let got = (share(path[0], first, TASK), share(path[path.len() - 1], second, TASK));
    assert!((got.0 - want.0).abs() < NEAR && (got.1 - want.1).abs() < NEAR, "from {first:?} to {second:?}: {got:?}, want {want:?}");
    assert_eq!(check_session(&s), Ok(()), "from {first:?} to {second:?}");
}

#[test]
fn of_pairs_that_are_as_short_the_one_nearest_the_middles_of_the_sides_is_taken() {
    // A BPMN Task, 1 by 0.75 in, has three points on each side, a quarter apart. The second Task stands beside the first or below it, moved by the first number up or to the right; then the
    // shares of the two sides that the ends stand at, beside and below.
    for (by, beside, below) in [
        (0.0, (0.5, 0.5), (0.5, 0.5)),
        (0.05, (0.5, 0.5), (0.5, 0.5)),
        (-0.05, (0.5, 0.5), (0.5, 0.5)),
        // From three quarters the way is 0.0125 in shorter here than from the middle, where the VSDX application stays.
        (0.1, (0.75, 0.5), (0.5, 0.5)),
        (-0.1, (0.5, 0.75), (0.5, 0.5)),
        (0.2, (0.75, 0.5), (0.75, 0.5)),
        (-0.2, (0.5, 0.75), (0.5, 0.75)),
        (0.25, (0.75, 0.5), (0.75, 0.5)),
        (-0.25, (0.5, 0.75), (0.5, 0.75)),
        (0.5, (0.75, 0.25), (0.75, 0.25)),
        (-0.5, (0.25, 0.75), (0.25, 0.75)),
    ] {
        assert_shares((6.0, 4.0 + by), beside);
        assert_shares((2.0 + by, 1.5), below);
    }
}
