//! **A connector in a group leaves its shapes on the sides the page shows** (rule 7): inside a group that is moved, turned or mirrored the route is worked
//! out in the group's frame, and on the page it is the route of the same drawing with no group.
//!
//! The drawing with no group is **posed the same way without ever being grouped**: its boxes turn and flip as one, about the middle of the box round them, which is how a
//! group of them does. A group is not taken apart to get it, so that the comparison reads nothing that Ungroup writes.
//!
//! Every drawing is two rectangles, the second to the right of the first and higher (level with it at 30 degrees), and a right-angle connector between them: glued to
//! the points that face each other (the first's right, the second's left), or to the whole of each.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::draw::group::group::{at, group, parent_to_page, pose};
use crate::draw::shapes::edit::{doc, drop_shape, geometry, id_of};
use crate::{blank_session, check_session, run};

/// How near two places on the page are the same, in inches.
const SAME: f64 = 1.0e-9;

const ENDS: [Ends; 2] = [Ends::Points, Ends::Whole];

/// The mirroring of the inner group of [`nested`].
const ACROSS: &[(&str, &str)] = &[("shape.flip", r#"{"axis": "horizontal"}"#)];

/// The group as it was made, turned by the quarter turns and flipped either way and both.
const POSES: [Pose; 6] = [
    ("turned by 90", &[("shape.rotate", r#"{"by": 90}"#)]),
    ("turned by 180", &[("shape.rotate", r#"{"by": 180}"#)]),
    ("turned by 270", &[("shape.rotate", r#"{"by": 270}"#)]),
    ("flipped across", &[("shape.flip", r#"{"axis": "horizontal"}"#)]),
    ("flipped down", &[("shape.flip", r#"{"axis": "vertical"}"#)]),
    ("flipped both ways", &[("shape.flip", r#"{"axis": "horizontal"}"#), ("shape.flip", r#"{"axis": "vertical"}"#)]),
];

/// How the ends of the connector are glued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ends {
    Points,
    Whole,
}

/// The drawing before it is grouped: the two boxes and the connector between them.
struct Drawing {
    s: Session,
    a: u32,
    b: u32,
    connector: u32,
}

type P = (f64, f64);

/// What is done to the group, by command and parameters (`ids` is added).
type Pose = (&'static str, &'static [(&'static str, &'static str)]);

fn drawing(ends: Ends) -> Drawing {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let (from, to) = match ends {
        Ends::Points => (json!({"id": a, "point": 1}), json!({"id": b, "point": 3})),
        Ends::Whole => {
            for id in [a, b] {
                run(&mut s, "sheet.delete_section", json!({"id": id, "section": "Connections"}));
            }
            (json!({"id": a}), json!({"id": b}))
        }
    };
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": from, "to": to})));
    Drawing { s, a, b, connector }
}

/// Two Processes on a page of a flowchart that flows to the right, placed as the boxes of [`drawing`], and the connector from the right point of the first to the left point of the second.
fn flowchart() -> Drawing {
    let mut s = blank_session();
    run(&mut s, "page.set_routing", json!({"style": "flowchart", "direction": "left_to_right", "between_shapes": {"x": 0.375, "y": 0.375}}));
    let [a, b] = [(2.0, 2.0), (6.0, 4.0)].map(|(x, y)| drop_shape(&mut s, "process", x, y));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 1}, "to": {"id": b, "point": 0}})));
    Drawing { s, a, b, connector }
}

/// Puts `pose` on the shapes `ids` together: a group, or the shapes themselves.
fn apply(s: &mut Session, ids: &[u32], pose: &[(&str, &str)]) {
    for (command, params) in pose {
        let mut params: Json = serde_json::from_str(params).unwrap();
        params["ids"] = json!(ids);
        run(s, command, params);
    }
}

/// The route of the connector `id` on the page: its rows carried through its own frame and the frames of the groups it is in.
fn route_on_page(s: &Session, id: u32) -> Vec<P> {
    let d = doc(s);
    let own = pose(d, &at(d, id));
    geometry(d, id).iter().map(|(_, x, y)| parent_to_page(d, id, own.up((*x, *y)))).collect()
}

fn corners(s: &Session, id: u32) -> [P; 4] {
    shape_corners(doc(s), 1, id).unwrap()
}

fn same_route(got: &[P], want: &[P]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < SAME && (g.1 - w.1).abs() < SAME)
}

/// Whether `p` is inside the box of the four corners (in order round it) by more than `margin` inches.
fn inside(c: &[P; 4], p: P, margin: f64) -> bool {
    let sides: Vec<f64> = (0..4)
        .map(|i| {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            let side = (b.0 - a.0, b.1 - a.1);
            (side.0 * (p.1 - a.1) - side.1 * (p.0 - a.0)) / side.0.hypot(side.1)
        })
        .collect();
    sides.iter().all(|d| *d > margin) || sides.iter().all(|d| *d < -margin)
}

/// Whether the leg that starts at `end`, a place on the side of the box `of`, and goes on to `next` goes **out** of the box: a small step along it is neither in the box nor
/// on its side.
fn leaves(of: &[P; 4], end: P, next: P) -> bool {
    let (dx, dy) = (next.0 - end.0, next.1 - end.1);
    let length = dx.hypot(dy);
    let step = (end.0 + dx / length * 0.01, end.1 + dy / length * 0.01);
    !inside(of, step, -1.0e-6)
}

/// What is wrong with the first and the last leg of the route of the connector, which leave the boxes they start on.
fn legs_going_in(s: &Session, d: &Drawing) -> Vec<String> {
    let route = route_on_page(s, d.connector);
    let n = route.len();
    if n < 2 {
        return vec![format!("no route: {route:?}")];
    }
    [(d.a, route[0], route[1], "first"), (d.b, route[n - 1], route[n - 2], "last")]
        .into_iter()
        .filter(|(shape, end, next, _)| !leaves(&corners(s, *shape), *end, *next))
        .map(|(shape, _, _, which)| format!("the {which} leg goes into its shape: {route:?}, box {:?}", corners(s, shape)))
        .collect()
}

/// The drawing with its boxes and connector grouped → the drawing and the group.
fn grouped(ends: Ends) -> (Drawing, u32) {
    let mut d = drawing(ends);
    let group = group(&mut d.s, &[d.a, d.b, d.connector]);
    (d, group)
}

/// Moves member `id` by `(dx, dy)` inches on the page.
fn move_member(s: &mut Session, id: u32, (dx, dy): (f64, f64)) {
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
}

/// What is wrong with the route of the connector of a grouped drawing against the one of the same drawing with no group, after `by` moves the second box of both and
/// both are routed again.
fn unlike_with_no_group(grouped: &mut Drawing, apart: &mut Drawing, by: P) -> Vec<String> {
    move_member(&mut grouped.s, grouped.b, by);
    move_member(&mut apart.s, apart.b, by);
    let (got, want) = (corners(&grouped.s, grouped.b), corners(&apart.s, apart.b));
    assert!(same_route(&got, &want), "the fixture: the second box is at {got:?} and {want:?}");
    assert_eq!(check_session(&grouped.s), Ok(()));
    let (got, want) = (route_on_page(&grouped.s, grouped.connector), route_on_page(&apart.s, apart.connector));
    let mut wrong = legs_going_in(&grouped.s, grouped);
    if !same_route(&got, &want) {
        wrong.push(format!("the route in the group is {got:?}, with no group {want:?}"));
    }
    wrong
}

#[test]
fn a_connector_of_a_group_that_is_moved_keeps_its_route() {
    for ends in ENDS {
        let mut d = drawing(ends);
        let before = route_on_page(&d.s, d.connector);
        let group = group(&mut d.s, &[d.a, d.b, d.connector]);
        run(&mut d.s, "shape.move", json!({"ids": [group], "dx": 3.0, "dy": 0.0}));
        let after = route_on_page(&d.s, d.connector);
        let moved: Vec<P> = before.iter().map(|p| (p.0 + 3.0, p.1)).collect();
        assert!(same_route(&after, &moved), "{ends:?}: the route {before:?} is now {after:?}");
        assert_eq!(legs_going_in(&d.s, &d), Vec::<String>::new(), "{ends:?}");
        assert_eq!(check_session(&d.s), Ok(()));
    }
}

/// The route in a group that is turned by a quarter turn or flipped, after one member moves, for `ends`.
fn routes_as_with_no_group_in_every_pose(ends: Ends) {
    let mut wrong = Vec::new();
    for (name, pose) in POSES {
        let (mut one, group_one) = grouped(ends);
        let mut two = drawing(ends);
        apply(&mut one.s, &[group_one], pose);
        let boxes = [two.a, two.b];
        apply(&mut two.s, &boxes, pose);
        let found = unlike_with_no_group(&mut one, &mut two, (0.5, 0.0));
        wrong.extend(found.into_iter().map(|what| format!("{ends:?}, {name}: {what}")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_connector_between_points_of_a_turned_or_flipped_group_is_routed_as_on_the_page() {
    routes_as_with_no_group_in_every_pose(Ends::Points);
}

#[test]
fn a_connector_between_the_wholes_of_two_shapes_of_a_turned_or_flipped_group_is_routed_as_on_the_page() {
    routes_as_with_no_group_in_every_pose(Ends::Whole);
}

#[test]
fn a_flowcharts_line_between_points_of_a_turned_or_flipped_group_turns_by_the_way_it_runs_on_the_page() {
    let mut wrong = Vec::new();
    for (name, pose) in POSES {
        let (mut one, mut two) = (flowchart(), flowchart());
        let of_one = group(&mut one.s, &[one.a, one.b, one.connector]);
        apply(&mut one.s, &[of_one], pose);
        let boxes = [two.a, two.b];
        apply(&mut two.s, &boxes, pose);
        let found = unlike_with_no_group(&mut one, &mut two, (0.5, 0.0));
        wrong.extend(found.into_iter().map(|what| format!("{name}: {what}")));
        // Turned by a quarter turn the line runs across the flow, between boxes that stand apart: half of 0.375 in before its end. Else it is as far out of its begin.
        let route = route_on_page(&one.s, one.connector);
        let across = matches!(name, "turned by 90" | "turned by 270");
        let leg = if across { [route[route.len() - 2], route[route.len() - 1]] } else { [route[0], route[1]] };
        let long = (leg[1].0 - leg[0].0).hypot(leg[1].1 - leg[0].1);
        if route.len() != 4 || (long - 0.1875).abs() > SAME {
            wrong.push(format!("{name}: the leg does not stand where a line {} the flow turns: {route:?}", if across { "across" } else { "along" }));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An inner group of the two boxes and the connector, mirrored, in an outer group with an ellipse, turned by `turn`.
fn nested(ends: Ends, turn: Option<&str>) -> Drawing {
    let (mut d, inner) = grouped(ends);
    apply(&mut d.s, &[inner], ACROSS);
    let other = drop_shape(&mut d.s, "ellipse", 9.0, 2.0);
    let outer = group(&mut d.s, &[inner, other]);
    if let Some(turn) = turn {
        apply(&mut d.s, &[outer], &[("shape.rotate", turn)]);
    }
    d
}

/// The shapes of [`nested`] in the same places, with no group.
fn nested_with_no_group(ends: Ends, turn: Option<&str>) -> Drawing {
    let mut d = drawing(ends);
    let boxes = [d.a, d.b];
    apply(&mut d.s, &boxes, ACROSS);
    let other = drop_shape(&mut d.s, "ellipse", 9.0, 2.0);
    if let Some(turn) = turn {
        apply(&mut d.s, &[d.a, d.b, other], &[("shape.rotate", turn)]);
    }
    d
}

#[test]
fn a_connector_in_a_mirrored_group_that_is_in_a_group_is_routed_as_on_the_page() {
    let mut wrong = Vec::new();
    for ends in ENDS {
        for turn in [None, Some(r#"{"by": 90}"#)] {
            let (mut one, mut two) = (nested(ends, turn), nested_with_no_group(ends, turn));
            let found = unlike_with_no_group(&mut one, &mut two, (0.0, 0.5));
            wrong.extend(found.into_iter().map(|what| format!("{ends:?}, mirrored in a group turned {turn:?}: {what}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_first_leg_in_a_group_turned_by_30_degrees_does_not_cross_its_own_box() {
    for ends in ENDS {
        // The second box level with the first, so that a whole end stands on the middle of a side: an end at a corner can leave along an edge and go into no box.
        let mut d = drawing(ends);
        move_member(&mut d.s, d.b, (0.0, -2.0));
        let group = group(&mut d.s, &[d.a, d.b, d.connector]);
        apply(&mut d.s, &[group], &[("shape.rotate", r#"{"by": 30}"#)]);
        move_member(&mut d.s, d.b, (0.5, 0.0));
        let route = route_on_page(&d.s, d.connector);
        let (from, to) = (corners(&d.s, d.a), corners(&d.s, d.b));
        let what = format!("{ends:?}: {route:?}");
        assert!(route.len() >= 2, "{what}");
        for (box_of, leg) in [(from, [route[0], route[1]]), (to, [route[route.len() - 1], route[route.len() - 2]])] {
            let crosses = (1..=200).any(|i| {
                let t = f64::from(i) / 200.0;
                inside(&box_of, (leg[0].0 + (leg[1].0 - leg[0].0) * t, leg[0].1 + (leg[1].1 - leg[0].1) * t), 1.0e-6)
            });
            assert!(!crosses, "{what}: the leg {leg:?} crosses its own box {box_of:?}");
        }
        assert_eq!(check_session(&d.s), Ok(()), "{ends:?}");
    }
}
