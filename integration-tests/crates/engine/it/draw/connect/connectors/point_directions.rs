//! A line leaves a connection point the same way whether the point faces into its shape, as an ordinary point does, or out of it, as the points of a drawing of DiaCraft 0.3.0 and before do
//! (`docs/commands/connectors.md` "The way an end leaves"): on a shape as it is drawn, turned, flipped and in a group, for a point on each kind of place. The cells of the
//! point stay as they are.

mod inner_points;
mod open_symbols;

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::draw::connect::conn_points::conn_points::{points, put_point};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, check_session, run};

/// The row of the point, past the four of the stencil's Rectangle.
const ROW: u32 = 4;

/// How the shape stands when the line is added.
#[derive(Clone, Copy, Debug)]
enum Pose {
    AsDrawn,
    /// Turned by degrees.
    Turned(f64),
    /// Mirrored, by the axis the command names.
    Flipped(&'static str),
    /// A member of a group that is turned by degrees.
    InGroup(f64),
}

type P = (f64, f64);

/// A box of 2 by 1 in about (5, 5) with a point at a place of its own frame that faces `cells`, standing as `pose` says, and a line from the point to `to`: the session, the box and the line.
fn drawing(at: P, cells: P, pose: Pose, to: P) -> (Session, u32, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "legacy.rectangle", 5.0, 5.0);
    run(&mut s, "shape.resize", json!({"id": id, "x": 4.0, "y": 4.5, "width": 2.0, "height": 1.0}));
    put_point(&mut s, id, ROW, at, cells);
    match pose {
        Pose::AsDrawn => {}
        Pose::Turned(angle) => drop(run(&mut s, "shape.rotate", json!({"ids": [id], "angle": angle}))),
        Pose::Flipped(axis) => drop(run(&mut s, "shape.flip", json!({"ids": [id], "axis": axis}))),
        Pose::InGroup(angle) => {
            let beside = drop_shape(&mut s, "legacy.rectangle", 5.0, 3.0);
            let group = id_of(&run(&mut s, "shape.group", json!({"ids": [id, beside]})));
            run(&mut s, "shape.rotate", json!({"ids": [group], "angle": angle}));
        }
    }
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": id, "point": ROW}, "to": {"x": to.0, "y": to.1}})));
    (s, id, line)
}

/// The way of the first leg of a route, as a step along an axis.
fn first_way(route: &[P]) -> P {
    let (dx, dy) = (route[1].0 - route[0].0, route[1].1 - route[0].1);
    if dx.abs() >= dy.abs() { (dx.signum(), 0.0) } else { (0.0, dy.signum()) }
}

fn same(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-6 && (p.1 - q.1).abs() < 1.0e-6)
}

#[test]
fn a_line_leaves_a_point_that_faces_in_as_it_leaves_one_that_faces_out() {
    use Pose::{AsDrawn, Flipped, InGroup, Turned};
    let (up, down, left, right) = ((0.0, 1.0), (0.0, -1.0), (-1.0, 0.0), (1.0, 0.0));
    let slanted = (-std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2);
    // The place of the point, the direction that goes out of the shape there, the pose, and the way the line leaves on the page.
    let cases = [
        ("the right side", (2.0, 0.5), right, AsDrawn, right),
        ("the left side", (0.0, 0.5), left, AsDrawn, left),
        ("the top", (1.0, 1.0), up, AsDrawn, up),
        ("the bottom", (1.0, 0.0), down, AsDrawn, down),
        ("a side near its end", (2.0, 0.9), right, AsDrawn, right),
        ("a corner", (2.0, 1.0), right, AsDrawn, right),
        ("the right side turned by 90 degrees", (2.0, 0.5), right, Turned(90.0), up),
        ("the right side turned by 30 degrees", (2.0, 0.5), right, Turned(30.0), right),
        ("the top turned by 200 degrees", (1.0, 1.0), up, Turned(200.0), down),
        ("the right side flipped left to right", (2.0, 0.5), right, Flipped("horizontal"), left),
        ("the top flipped top to bottom", (1.0, 1.0), up, Flipped("vertical"), down),
        ("a member of a group", (2.0, 0.5), right, InGroup(0.0), right),
        ("a member of a group turned by 90 degrees", (2.0, 0.5), right, InGroup(90.0), up),
        ("inside the box, near the right side", (1.8, 0.5), right, AsDrawn, right),
        ("inside the box, above the middle", (1.0, 0.7), up, AsDrawn, up),
        ("outside the box, over the top", (1.0, 1.2), up, AsDrawn, up),
        ("a slanted edge, straight out", (0.5, 0.5), left, AsDrawn, left),
        ("a slanted edge, across it", (0.5, 0.75), slanted, AsDrawn, left),
        ("a slanted edge of a turned shape", (0.5, 0.5), left, Turned(90.0), down),
    ];
    let mut wrong = Vec::new();
    for (name, at, out, pose, way) in cases {
        for to in [(9.0, 7.25), (1.0, 1.5)] {
            let mut routes = Vec::new();
            for cells in [out, (0.0 - out.0, 0.0 - out.1)] {
                let (mut s, id, line) = drawing(at, cells, pose, to);
                let added = route(doc(&s), line);
                // The line is routed again when its shape moves.
                run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.125, "dy": 0.0}));
                let moved = route(doc(&s), line);
                let held = points(&s, id)[ROW as usize].dir;
                assert!((held.0 - cells.0).abs() < 1.0e-9 && (held.1 - cells.1).abs() < 1.0e-9, "{name}: the point keeps its cells: {held:?}");
                assert!(shape_corners(doc(&s), 1, id).is_some());
                assert_eq!(check_session(&s), Ok(()), "{name}");
                routes.push([added, moved]);
            }
            let [faces_out, faces_in] = [&routes[0], &routes[1]];
            let as_wanted = faces_out.iter().chain(faces_in).all(|route| first_way(route) == way);
            if !as_wanted || !same(&faces_out[0], &faces_in[0]) || !same(&faces_out[1], &faces_in[1]) {
                wrong.push(format!("{name}, to {to:?}: out {faces_out:.3?}, in {faces_in:.3?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of the lines are not as they were:\n{}", wrong.len(), wrong.join("\n"));
}
