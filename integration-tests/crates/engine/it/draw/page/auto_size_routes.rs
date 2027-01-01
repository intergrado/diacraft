//! Auto Size counts a connector's route as it counts a shape: a route that a command made or moved past the page's edge makes the page grow.
//!
//! A rectangle is 1.5 by 1, and a route that leaves it by a side goes 0.1875 in past it. The sheet is the whole paper in a
//! `sideways_borderless_session` (11 by 8.5), and the paper less its quarter-inch margins in a `blank_session`.

mod auto_size_absent;
mod auto_size_delete;
mod auto_size_drawio;
mod auto_size_shrink;
mod auto_size_turned_on;
mod auto_size_whole;
mod auto_size_zero;
mod drop_auto_size;

use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use serde_json::{Value as Json, json};

use crate::{blank_session, check_session, run, sideways_borderless_session, snapshot};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

pub(crate) fn id_of(answer: &Json) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The page's width and height.
pub(crate) fn size(s: &mut Session) -> (f64, f64) {
    let setup = run(s, "page.setup", json!({}));
    let paper = |name: &str| setup[name].as_f64().unwrap();
    (paper("width"), paper("height"))
}

pub(crate) fn drop_at(s: &mut Session, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y})))
}

pub(crate) fn auto_size(s: &mut Session, on: bool) {
    run(s, "page.auto_size", json!({"on": on}));
}

/// The connection point at the middle of the right side of shape `id`, or of the left side.
pub(crate) fn side(s: &Session, id: u32, right: bool) -> u32 {
    let points = connection_points(s.document().unwrap(), 1, id);
    let way = if right { 1.0 } else { -1.0 };
    points.iter().max_by(|a, b| (a.x * way).total_cmp(&(b.x * way))).map(|p| p.index).unwrap()
}

/// A connector from the right side of `a` to the right side of `b`, or from left to left.
fn join(s: &mut Session, a: u32, b: u32, right: bool) -> u32 {
    let (from, to) = (side(s, a, right), side(s, b, right));
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": a, "point": from}, "to": {"id": b, "point": to}})))
}

/// The corners of a connector's route, in paper inches.
pub(crate) fn corners(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    let path = run(s, "connector.path", json!({"id": id}));
    path["points"].as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect()
}

/// The furthest right and the furthest left the route goes.
fn reach(s: &mut Session, id: u32) -> (f64, f64) {
    let xs: Vec<f64> = corners(s, id).iter().map(|p| p.0).collect();
    (xs.iter().copied().fold(f64::NEG_INFINITY, f64::max), xs.iter().copied().fold(f64::INFINITY, f64::min))
}

/// The first leg of the route that goes up or down.
fn upright_leg(s: &mut Session, id: u32) -> usize {
    corners(s, id).windows(2).position(|w| near(w[0].0, w[1].0) && !near(w[0].1, w[1].1)).unwrap()
}

/// A Letter page held upright, with Auto Size on, and two rectangles by its right edge. The route between their right sides goes to x 8.525, past
/// the page's 8.5.
fn joined_by_the_right_edge() -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    auto_size(&mut s, true);
    let a = drop_at(&mut s, 7.5875, 8.0);
    let b = drop_at(&mut s, 7.5875, 6.0);
    assert_eq!(size(&mut s), (8.5, 11.0), "both shapes are inside the page");
    (s, a, b)
}

#[test]
fn a_route_that_runs_past_the_edge_grows_the_page_and_the_next_move_changes_nothing() {
    let (mut s, a, b) = joined_by_the_right_edge();
    let wire = join(&mut s, a, b, true);
    assert!(near(reach(&mut s, wire).0, 8.525), "the route goes 0.025 past the edge: {:?}", corners(&mut s, wire));
    assert_eq!(size(&mut s), (16.5, 11.0), "one sheet of 8 across, for the connector alone");
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": -0.5}));
    assert_eq!(size(&mut s), (16.5, 11.0), "nothing more");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn one_undo_takes_back_the_route_and_the_growth_together() {
    let (mut s, a, b) = joined_by_the_right_edge();
    let before = snapshot(&s);
    join(&mut s, a, b, true);
    assert_eq!(size(&mut s), (16.5, 11.0));
    assert_eq!(s.history().unwrap().undo_len(), before.undo_steps + 1, "one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(size(&mut s), (8.5, 11.0));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn a_route_past_the_left_edge_carries_the_drawing_and_every_end_holds() {
    let mut s = sideways_borderless_session();
    auto_size(&mut s, true);
    let a = drop_at(&mut s, 0.9125, 6.0);
    let b = drop_at(&mut s, 0.9125, 3.0);
    let wire = join(&mut s, a, b, false);
    assert_eq!(size(&mut s), (22.0, 8.5), "a sheet on the left, for the connector alone");
    assert!(near(reach(&mut s, wire).1, 11.0 - 0.025), "carried with its shapes: {:?}", corners(&mut s, wire));
    let points = corners(&mut s, wire);
    let (first, last) = (points[0], points[points.len() - 1]);
    for (end, id) in [(first, a), (last, b)] {
        let held = connection_points(s.document().unwrap(), 1, id).iter().any(|p| near(p.x, end.0) && near(p.y, end.1));
        assert!(held, "the end at {end:?} is on a point of shape {id}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_moved_so_that_its_connector_passes_the_edge_grows_the_page() {
    let mut s = sideways_borderless_session();
    auto_size(&mut s, true);
    let a = drop_at(&mut s, 5.0, 6.0);
    let b = drop_at(&mut s, 5.0, 3.0);
    let wire = join(&mut s, a, b, true);
    assert_eq!(size(&mut s), (11.0, 8.5));
    // `b` ends at x 10.9, inside the page; the route from the right of `a` to the right of `b` goes past it.
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 5.15, "dy": 0.0}));
    assert!(reach(&mut s, wire).0 > 11.0, "{:?}", corners(&mut s, wire));
    assert_eq!(size(&mut s), (22.0, 8.5));
}

/// A connector that goes along with both its shapes keeps its route as it is, and the page grows for where that route is now.
#[test]
fn a_connector_carried_past_the_edge_by_both_its_shapes_grows_the_page() {
    let mut s = sideways_borderless_session();
    auto_size(&mut s, true);
    let (a, b) = (drop_at(&mut s, 9.0, 6.0), drop_at(&mut s, 9.0, 3.0));
    let wire = join(&mut s, a, b, true);
    let before = corners(&mut s, wire);
    assert_eq!(size(&mut s), (11.0, 8.5), "the route goes to x 9.9375");
    run(&mut s, "shape.move", json!({"ids": [a, b], "dx": 1.1, "dy": 0.0}));
    let after = corners(&mut s, wire);
    assert!(before.len() == after.len() && before.iter().zip(&after).all(|(p, q)| near(p.0 + 1.1, q.0) && near(p.1, q.1)), "{before:?}, {after:?}");
    assert_eq!(size(&mut s), (22.0, 8.5), "both shapes end at x 10.85, and the route goes past the edge");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_route_that_only_touches_the_edge_leaves_the_page_and_one_that_passes_it_does_not() {
    let mut s = sideways_borderless_session();
    auto_size(&mut s, true);
    let a = drop_at(&mut s, 10.0625, 6.0);
    let b = drop_at(&mut s, 10.0625, 3.0);
    let wire = join(&mut s, a, b, true);
    assert!(near(reach(&mut s, wire).0, 11.0), "{:?}", corners(&mut s, wire));
    assert_eq!(size(&mut s), (11.0, 8.5), "a box that only touches the edge does not grow the page");
    run(&mut s, "shape.move", json!({"ids": [a, b], "dx": 0.01, "dy": 0.0}));
    assert_eq!(size(&mut s), (22.0, 8.5), "the route was carried past the edge");
}

#[test]
fn a_connector_past_the_edge_is_left_until_a_command_routes_it_and_auto_size_is_on() {
    let mut s = sideways_borderless_session();
    let a = drop_at(&mut s, 10.1, 6.0);
    let b = drop_at(&mut s, 10.1, 3.0);
    let loose = drop_at(&mut s, 3.0, 3.0);
    let wire = join(&mut s, a, b, true);
    assert!(reach(&mut s, wire).0 > 11.0, "{:?}", corners(&mut s, wire));
    assert_eq!(size(&mut s), (11.0, 8.5), "with Auto Size off a route grows nothing");
    auto_size(&mut s, true);
    assert_eq!(size(&mut s), (11.0, 8.5), "turning it on grows nothing");
    run(&mut s, "shape.move", json!({"ids": [loose], "dx": 1.0, "dy": 0.0}));
    assert_eq!(size(&mut s), (11.0, 8.5), "a move of another shape leaves the connector");
    run(&mut s, "shape.delete", json!({"ids": [loose]}));
    assert_eq!(size(&mut s), (11.0, 8.5), "a delete grows nothing");
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.0, "dy": -0.5}));
    assert_eq!(size(&mut s), (22.0, 8.5), "a move that routes it again grows the page");
}

#[test]
fn reset_connector_grows_the_page_and_a_reroute_setting_routes_nothing() {
    let mut s = sideways_borderless_session();
    let a = drop_at(&mut s, 10.1, 6.0);
    let b = drop_at(&mut s, 10.1, 3.0);
    let wire = join(&mut s, a, b, true);
    // A path made by hand, inside the page, which Reset Connector routes again.
    let leg = upright_leg(&mut s, wire);
    run(&mut s, "connector.edit_path", json!({"id": wire, "leg": leg, "to": 10.95}));
    assert!(reach(&mut s, wire).0 < 11.0, "{:?}", corners(&mut s, wire));
    auto_size(&mut s, true);
    run(&mut s, "connector.reroute", json!({"ids": [wire], "mode": "never"}));
    assert_eq!(size(&mut s), (11.0, 8.5), "the setting routes nothing");
    run(&mut s, "connector.reset", json!({"ids": [wire]}));
    assert!(reach(&mut s, wire).0 > 11.0, "{:?}", corners(&mut s, wire));
    assert_eq!(size(&mut s), (22.0, 8.5));
}

#[test]
fn a_reconnected_end_that_routes_past_the_edge_grows_the_page() {
    let mut s = sideways_borderless_session();
    auto_size(&mut s, true);
    let a = drop_at(&mut s, 8.0, 6.0);
    let b = drop_at(&mut s, 10.1, 3.0);
    let from = side(&s, a, true);
    let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a, "point": from}, "to": {"x": 5.0, "y": 3.0}})));
    assert_eq!(size(&mut s), (11.0, 8.5));
    let to = side(&s, b, true);
    run(&mut s, "connector.reconnect", json!({"id": wire, "end": "end", "target": {"id": b, "point": to}}));
    assert!(reach(&mut s, wire).0 > 11.0, "{:?}", corners(&mut s, wire));
    assert_eq!(size(&mut s), (22.0, 8.5));
}

#[test]
fn a_leg_dragged_past_the_edge_grows_the_page() {
    let mut s = sideways_borderless_session();
    auto_size(&mut s, true);
    let a = drop_at(&mut s, 8.0, 6.0);
    let b = drop_at(&mut s, 8.0, 3.0);
    let wire = join(&mut s, a, b, true);
    assert_eq!(size(&mut s), (11.0, 8.5));
    let leg = upright_leg(&mut s, wire);
    run(&mut s, "connector.edit_path", json!({"id": wire, "leg": leg, "to": 11.4}));
    assert_eq!(size(&mut s), (22.0, 8.5));
}

#[test]
fn a_connector_style_that_routes_past_the_edge_grows_the_page() {
    let mut s = sideways_borderless_session();
    let a = drop_at(&mut s, 10.1, 6.0);
    let b = drop_at(&mut s, 10.1, 3.0);
    let wire = join(&mut s, a, b, true);
    run(&mut s, "connector.style", json!({"ids": [wire], "style": "straight"}));
    assert!(reach(&mut s, wire).0 < 11.0, "{:?}", corners(&mut s, wire));
    auto_size(&mut s, true);
    run(&mut s, "connector.style", json!({"ids": [wire], "style": "right_angle"}));
    assert_eq!(size(&mut s), (22.0, 8.5));
}

#[test]
fn a_line_jump_that_bulges_past_the_edge_grows_the_page() {
    let mut s = sideways_borderless_session();
    auto_size(&mut s, true);
    let wire = |s: &mut Session, from: (f64, f64), to: (f64, f64)| {
        run(s, "connector.add", json!({"page": 1, "from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}}));
    };
    // Its long leg stands 0.1875 in to the right of its ends, at x 10.9.
    wire(&mut s, (10.7125, 7.0), (10.7125, 2.0));
    // Up just past the upright line and across it: a jump is made only where the crossed line goes on for half the jump past it, along its route.
    wire(&mut s, (10.95, 3.0), (10.0, 6.0));
    assert_eq!(size(&mut s), (11.0, 8.5));
    // The upright line hops the level leg, to its right, with a hop ten times the usual size.
    run(&mut s, "connector.line_jumps", json!({"code": 2, "dir_y": 2, "factor_y": 10}));
    assert_eq!(size(&mut s), (22.0, 8.5));
}

#[test]
fn a_connector_moved_by_itself_is_measured_by_its_route() {
    let mut s = sideways_borderless_session();
    let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 4.0, "y": 6.0}, "to": {"x": 9.0, "y": 5.0}})));
    let leg = upright_leg(&mut s, wire);
    run(&mut s, "connector.edit_path", json!({"id": wire, "leg": leg, "to": 10.5}));
    auto_size(&mut s, true);
    // The ends go to x 9.6 at most; the path goes to 11.1.
    run(&mut s, "shape.move", json!({"ids": [wire], "dx": 0.6, "dy": 0.0}));
    assert!(reach(&mut s, wire).0 > 11.0, "{:?}", corners(&mut s, wire));
    assert_eq!(size(&mut s), (22.0, 8.5));
}
