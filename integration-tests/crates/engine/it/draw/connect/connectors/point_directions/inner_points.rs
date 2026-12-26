//! A connection point that faces no way and stands inside its shape's box, near a side (`docs/commands/connectors.md` "The way an end leaves"): the side points of a
//! Semi-circle stand 0.07 of its width in from the sides, a Semi-ellipse's at 0.15 and 0.72. A line leaves the shape by that side and does not run across it.

use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners};
use serde_json::json;

use crate::draw::connect::connectors::connect_style::drawn;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{check_session, run};

/// The connection points of the Semi-circle and the Semi-ellipse by `IX`: the left one and the right one.
const LEFT: u32 = 2;
const RIGHT: u32 = 3;

/// The connection points of the stencil's Rectangle by `IX`: bottom, right, top, left.
const BOTTOM: u32 = 0;
const EAST: u32 = 1;
const TOP: u32 = 2;
const WEST: u32 = 3;

/// The extent of a box: left, bottom, right, top.
#[derive(Clone, Copy, Debug)]
struct Extent {
    low: P,
    high: P,
}

type P = (f64, f64);

fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

fn extent(s: &Session, id: u32) -> Extent {
    let corners = shape_corners(doc(s), 1, id).expect("a box");
    let mut e = Extent { low: corners[0], high: corners[0] };
    for (x, y) in corners {
        e.low = (e.low.0.min(x), e.low.1.min(y));
        e.high = (e.high.0.max(x), e.high.1.max(y));
    }
    e
}

fn point(s: &Session, id: u32, index: u32) -> P {
    let p = connection_points(doc(s), 1, id).into_iter().find(|p| p.index == index).expect("a point");
    (p.x, p.y)
}

/// A connector from point `from.1` of shape `from.0` to point `to.1` of shape `to.0`.
fn connect(s: &mut Session, from: (u32, u32), to: (u32, u32)) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": from.0, "point": from.1}, "to": {"id": to.0, "point": to.1}})))
}

/// The way from the middle of the box `of` to its point `at`, on the longer of the two axes: the way out of the side the point is near.
fn way_out(of: Extent, at: P) -> P {
    let (dx, dy) = (at.0 - (of.low.0 + of.high.0) / 2.0, at.1 - (of.low.1 + of.high.1) / 2.0);
    if dx.abs() >= dy.abs() { (dx.signum(), 0.0) } else { (0.0, dy.signum()) }
}

/// Whether the level or upright piece from `a` to `b` goes through the inside of the box `of`.
fn enters(of: Extent, a: P, b: P) -> bool {
    let tiny = 1.0e-6;
    a.0.min(b.0) < of.high.0 - tiny && a.0.max(b.0) > of.low.0 + tiny && a.1.min(b.1) < of.high.1 - tiny && a.1.max(b.1) > of.low.1 + tiny
}

/// Asserts that connector `c` begins at point `at`, leaves it along `way` to past the side of the box `of`, and that no other leg enters that box.
#[track_caller]
fn assert_leaves(s: &Session, c: u32, of: Extent, at: P, way: P) -> Vec<P> {
    let got = route(doc(s), c);
    assert!((got[0].0 - at.0).abs() < 1.0e-6 && (got[0].1 - at.1).abs() < 1.0e-6, "the line begins at its point {at:?}: {got:?}");
    let next = got[1];
    let (across, along) = if way.0.abs() < 0.5 { (next.0 - at.0, next.1 - at.1) } else { (next.1 - at.1, next.0 - at.0) };
    assert!(across.abs() < 1.0e-6 && along * (way.0 + way.1) > 0.0, "the first leg runs {way:?}: {got:?}");
    let past = if way.0 < 0.0 {
        next.0 < of.low.0 - 1.0e-6
    } else if way.0 > 0.0 {
        next.0 > of.high.0 + 1.0e-6
    } else if way.1 < 0.0 {
        next.1 < of.low.1 - 1.0e-6
    } else {
        next.1 > of.high.1 + 1.0e-6
    };
    assert!(past, "the first leg leaves the box {of:?}: {got:?}");
    for leg in got.windows(2).skip(1) {
        assert!(!enters(of, leg[0], leg[1]), "no leg enters the box {of:?}: {got:?}");
    }
    assert_eq!(check_session(s), Ok(()));
    got
}

/// A Semi-circle at (2, 4) and a box at (6, 4).
fn semi_and_box(master: &str) -> (Session, u32, u32) {
    let mut s = drawing();
    let semi = drop_shape(&mut s, master, 2.0, 4.0);
    let other = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    (s, semi, other)
}

#[test]
fn from_the_left_point_of_a_semi_circle_the_line_leaves_to_the_left() {
    let (mut s, semi, other) = semi_and_box("semi_circle");
    let (at, of) = (point(&s, semi, LEFT), extent(&s, semi));
    assert!(at.0 > of.low.0 + 0.05, "the point stands inside the box: {at:?} {of:?}");
    let c = connect(&mut s, (semi, LEFT), (other, WEST));
    assert_leaves(&s, c, of, at, (-1.0, 0.0));
}

#[test]
fn from_the_right_point_of_a_semi_circle_the_line_is_one_level_leg() {
    let (mut s, semi, other) = semi_and_box("semi_circle");
    let (at, end) = (point(&s, semi, RIGHT), point(&s, other, WEST));
    let c = connect(&mut s, (semi, RIGHT), (other, WEST));
    let got = route(doc(&s), c);
    assert!(got.len() == 2 && (got[0].0 - at.0).abs() < 1.0e-6 && (got[1].0 - end.0).abs() < 1.0e-6, "one leg: {got:?}");
    assert!((got[0].1 - got[1].1).abs() < 1.0e-9, "level: {got:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// The left point of a Semi-circle turned or flipped by `command` leaves the box by the side it now stands near, with a box behind it.
#[track_caller]
fn assert_turned_leaves(command: &str, params: serde_json::Value) {
    let mut s = drawing();
    let semi = drop_shape(&mut s, "semi_circle", 4.0, 4.0);
    let mut params = params;
    params["ids"] = json!([semi]);
    run(&mut s, command, params);
    let (at, of) = (point(&s, semi, LEFT), extent(&s, semi));
    let way = way_out(of, at);
    // The box stands on the far side of the semi-circle, and the line goes round it to the box's point that faces back.
    let other = drop_shape(&mut s, "rectangle", 4.0 - way.0 * 3.0, 4.0 - way.1 * 3.0);
    let back = match way {
        (x, _) if x > 0.5 => EAST,
        (x, _) if x < -0.5 => WEST,
        (_, y) if y > 0.5 => TOP,
        _ => BOTTOM,
    };
    let c = connect(&mut s, (semi, LEFT), (other, back));
    assert_leaves(&s, c, of, at, way);
}

#[test]
fn a_semi_circle_turned_a_quarter_turn_is_left_by_the_side_its_point_is_near() {
    assert_turned_leaves("shape.rotate", json!({"angle": 90}));
    assert_turned_leaves("shape.rotate", json!({"angle": 270}));
}

#[test]
fn a_semi_circle_flipped_is_left_by_the_side_its_point_is_near() {
    assert_turned_leaves("shape.flip", json!({"axis": "horizontal"}));
}

#[test]
fn a_semi_circle_in_a_group_is_left_by_the_side_its_point_is_near() {
    let mut s = drawing();
    let semi = drop_shape(&mut s, "semi_circle", 4.0, 4.0);
    let beside = drop_shape(&mut s, "rectangle", 4.0, 5.5);
    run(&mut s, "shape.group", json!({"ids": [semi, beside]}));
    let (at, of) = (point(&s, semi, LEFT), extent(&s, semi));
    let other = drop_shape(&mut s, "rectangle", 7.0, 4.0);
    let c = connect(&mut s, (semi, LEFT), (other, WEST));
    assert_leaves(&s, c, of, at, (-1.0, 0.0));
}

#[test]
fn the_point_at_the_middle_of_a_shape_stays_a_free_end() {
    let mut s = drawing();
    // The 3-D box's first point is at the middle of its frame and faces no way.
    let middle = drop_shape(&mut s, "marketing.3-d-box", 2.0, 4.0);
    let other = drop_shape(&mut s, "rectangle", 6.0, 5.0);
    let (at, of, end) = (point(&s, middle, 0), extent(&s, middle), point(&s, other, WEST));
    assert!((at.0 - (of.low.0 + of.high.0) / 2.0).abs() < 1.0e-6 && (at.1 - (of.low.1 + of.high.1) / 2.0).abs() < 1.0e-6, "{at:?} {of:?}");
    let c = connect(&mut s, (middle, 0), (other, WEST));
    // The Z of a free end: out toward the other end, across half way, and in.
    let half = (at.0 + end.0) / 2.0;
    let want = [at, (half, at.1), (half, end.1), end];
    let got = route(doc(&s), c);
    assert!(got.len() == 4 && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1.0e-8 && (g.1 - w.1).abs() < 1.0e-8), "{got:?}, {want:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_semi_ellipses_point_leaves_by_the_side_it_is_within_a_quarter_of() {
    // At 0.15 of the width it stands within a quarter of the left side; at 0.72 of the height it is not within a quarter of the top, though that is nearer in inches.
    let (mut s, semi, other) = semi_and_box("semi_ellipse");
    let (at, of) = (point(&s, semi, LEFT), extent(&s, semi));
    let c = connect(&mut s, (semi, LEFT), (other, WEST));
    assert_leaves(&s, c, of, at, (-1.0, 0.0));
}

#[test]
fn a_curved_connector_leaves_to_the_left_too() {
    let (mut s, semi, other) = semi_and_box("semi_circle");
    let at = point(&s, semi, LEFT);
    let c = connect(&mut s, (semi, LEFT), (other, WEST));
    run(&mut s, "connector.style", json!({"style": "curved", "ids": [c]}));
    let line = drawn(doc(&s), c);
    assert!((line[0].0 - at.0).abs() < 1.0e-6 && (line[0].1 - at.1).abs() < 1.0e-6, "{line:?}");
    assert!(line[1].0 < at.0, "the curve leaves the point to the left: {line:?}");
    assert!(line.iter().any(|p| p.0 < at.0 - 0.05), "the curve goes out past the point before it turns: {line:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_in_the_way_is_gone_round_and_the_semi_circle_with_it() {
    // Where the line goes without the other shape in its way, to put that shape there.
    let (mut s, semi, other) = semi_and_box("semi_circle");
    let c = connect(&mut s, (semi, LEFT), (other, WEST));
    let free = route(doc(&s), c);
    let of = extent(&s, semi);
    let above = free.iter().any(|p| p.1 > of.high.1);
    let (mut s, semi, other) = semi_and_box("semi_circle");
    let level = if above { of.high.1 + 0.55 } else { of.low.1 - 0.55 };
    let blocker = drop_shape(&mut s, "rectangle", 3.6, level);
    run(&mut s, "shape.resize", json!({"id": blocker, "x": 3.0, "y": level - 0.5, "width": 1.0, "height": 1.0}));
    run(&mut s, "shape.set_behavior", json!({"ids": [blocker], "placement": "route_around"}));
    let (at, of, blocked) = (point(&s, semi, LEFT), extent(&s, semi), extent(&s, blocker));
    let c = connect(&mut s, (semi, LEFT), (other, WEST));
    let got = assert_leaves(&s, c, of, at, (-1.0, 0.0));
    for leg in got.windows(2) {
        assert!(!enters(blocked, leg[0], leg[1]), "no leg enters the shape in the way {blocked:?}: {got:?}");
    }
}
