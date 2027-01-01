//! The connection points of a symbol drawn as open lines with no fill, such as an AC source: they face no way, and a line leaves and reaches each by the side of the symbol's box it stands on.
//! A drawing that 0.3.0 saved (`open-symbols-saved-by-0.3.0.diacraft`, made by that program from the steps beside it) holds lines that reach such points along the
//! side: they stay until a line is routed again.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners};
use serde_json::json;

use super::{P, first_way, same};
use crate::draw::shapes::edit::{doc, id_of, route};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

const DRAWING: &[u8] = include_bytes!("open-symbols-saved-by-0.3.0.diacraft");

/// The shapes of the drawing.
const AC_SOURCE: u32 = 1;
const CHASSIS: u32 = 3;

/// The lines of the drawing: from the lower point of the AC source to the upper one of the DC source, from a free place to the point of the chassis, and from a free place to the whole of
/// the AC source.
const BETWEEN: u32 = 4;
const TO_CHASSIS: u32 = 5;
const TO_SOURCE: u32 = 6;

const UP: P = (0.0, 1.0);
const DOWN: P = (0.0, -1.0);

/// Each line with the corners 0.3.0 saved.
const STORED: [(u32, [P; 4]); 3] = [
    (BETWEEN, [(2.0, 7.744_094_488), (3.5, 7.744_094_488), (3.5, 6.2604), (5.0, 6.2604)]),
    (TO_CHASSIS, [(6.5, 2.5), (4.275, 2.5), (4.275, 4.125), (2.05, 4.125)]),
    (TO_SOURCE, [(0.25, 7.25), (1.125, 7.25), (1.125, 7.744_094_488), (2.0, 7.744_094_488)]),
];

/// The way out of the shape at the end of a route: from the end back along the last leg.
fn last_way(route: &[P]) -> P {
    let back: Vec<P> = route.iter().rev().copied().collect();
    first_way(&back)
}

#[track_caller]
fn assert_stored(s: &Session, lines: &[u32], when: &str) {
    for (id, want) in STORED.iter().filter(|(id, _)| lines.contains(id)) {
        let got = route(doc(s), *id);
        assert!(same(&got, want), "{when}: line {id} goes {got:?}, saved as {want:?}");
    }
}

/// The points of shape `id` that stand on one side of its box, each by its number with the way out of that side.
fn points_on_a_side(s: &Session, id: u32) -> Vec<(u32, P)> {
    let corners = shape_corners(doc(s), 1, id).expect("a box");
    let low = corners.iter().fold((f64::MAX, f64::MAX), |low, c| (low.0.min(c.0), low.1.min(c.1)));
    let high = corners.iter().fold((f64::MIN, f64::MIN), |high, c| (high.0.max(c.0), high.1.max(c.1)));
    let on = |a: f64, b: f64| (a - b).abs() < 1.0e-6;
    connection_points(doc(s), 1, id)
        .into_iter()
        .filter_map(|p| {
            let sides = [(on(p.x, low.0), (-1.0, 0.0)), (on(p.x, high.0), (1.0, 0.0)), (on(p.y, low.1), DOWN), (on(p.y, high.1), UP)];
            let mut held = sides.into_iter().filter(|(is_on, _)| *is_on).map(|(_, way)| way);
            held.next().filter(|_| held.next().is_none()).map(|way| (p.index, way))
        })
        .collect()
}

#[test]
fn a_line_reaches_a_point_of_an_open_symbol_by_the_side_it_stands_on_and_still_does_after_a_move() {
    let mut looked_at = 0;
    for master in ["ee-fundamental-items.ac-source", "ee-fundamental-items.dc-source", "ee-fundamental-items.chassis"] {
        let mut s = blank_session();
        let id = id_of(&run(&mut s, "shape.drop", json!({"page": 1, "stencil": "ee-fundamental-items", "master": master, "x": 5.0, "y": 5.0})));
        for (point, way) in points_on_a_side(&s, id) {
            // Farther along the side than away from it, so that a line with no way of its own to take comes in along the side.
            for along in [-3.0, 3.0] {
                let from = (5.0 + way.0 * 1.5 + way.1 * along, 5.0 + way.1 * 1.5 + way.0 * along);
                let line =
                    id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": from.0, "y": from.1}, "to": {"id": id, "point": point}})));
                assert_eq!(last_way(&route(doc(&s), line)), way, "{master}, point {point} from {from:?}");
                run(&mut s, "shape.move", json!({"page": 1, "ids": [id], "dx": 0.125, "dy": 0.0}));
                assert_eq!(last_way(&route(doc(&s), line)), way, "{master}, point {point} from {from:?}, after a move");
                looked_at += 1;
            }
        }
        assert_eq!(check_session(&s), Ok(()), "{master}");
    }
    assert_eq!(looked_at, 10, "two lines to each of the five points");
}

#[test]
fn a_line_reaches_the_top_of_an_open_path_from_above_and_an_arc_with_two_ends_by_one_corner() {
    // A line that is drawn on from its end is an open path with a box that keeps the angle of the first line, and the way out of its upper side is the nearest axis: up for a
    // line that rises by less than 45 degrees, to the left for a steeper one. The arc of one stroke is a shape with two ends.
    for (what, strokes, way) in [
        ("path", vec![("line", [[2.0, 2.2], [4.2, 3.6]]), ("line", [[4.2, 3.6], [5.0, 2.5]])], Some(UP)),
        ("steep path", vec![("line", [[2.0, 2.0], [3.5, 3.6]]), ("line", [[3.5, 3.6], [5.0, 2.5]])], Some((-1.0, 0.0))),
        ("arc", vec![("arc", [[2.0, 2.0], [5.0, 4.0]])], None),
    ] {
        let mut s = blank_session();
        let mut drawn = None;
        for (tool, points) in strokes {
            drawn = Some(id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": tool, "points": points, "continue": drawn}))));
        }
        let drawn = drawn.unwrap();
        let shape = doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), drawn).unwrap()).unwrap();
        assert_eq!(shape.sheet.cell("BeginX").is_some(), way.is_none(), "{what}: whether the shape has a begin and an end");
        let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 9.0, "y": 6.0}, "to": {"id": drawn, "x": 3.5, "y": 3.5}})));
        let got = route(doc(&s), line);
        if let Some(way) = way {
            assert_eq!(last_way(&got), way, "{what}: {got:?}");
        } else {
            // An end on a line comes in by the shorter route with fewer corners, whichever of its sides that takes.
            assert_eq!(got.len(), 3, "{what}: {got:?}");
            assert!([UP, (1.0, 0.0)].contains(&last_way(&got)), "{what}, from the side of the other end: {got:?}");
        }
        assert_eq!(check_session(&s), Ok(()), "{what}");
    }
}

#[test]
fn a_saved_drawing_keeps_its_routes_and_a_line_that_is_routed_again_goes_by_the_sides() {
    let dir = Dir::new();
    let all = [BETWEEN, TO_CHASSIS, TO_SOURCE];
    let mut s = opened(&dir.write("old.diacraft", DRAWING));
    assert_stored(&s, &all, "opened");
    for name in ["again.diacraft", "again.vsdx"] {
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        assert_stored(&s, &all, name);
        assert_stored(&opened(&dir.path(name)), &all, name);
    }

    // A line that is added goes by the side, and the saved one on the other side of the symbol stays.
    let added = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 0.5, "y": 2.5}, "to": {"id": CHASSIS, "point": 0}})));
    assert_eq!(last_way(&route(doc(&s), added)), UP);
    assert_stored(&s, &all, "with a line added");

    // A move routes the lines of the shape again, and no other.
    run(&mut s, "shape.move", json!({"page": 1, "ids": [AC_SOURCE], "dx": 0.25, "dy": 0.0}));
    let (between, to_source) = (route(doc(&s), BETWEEN), route(doc(&s), TO_SOURCE));
    assert_eq!((first_way(&between), last_way(&between)), (DOWN, UP), "{between:?}");
    assert_eq!(last_way(&to_source), DOWN, "{to_source:?}");
    assert_stored(&s, &[TO_CHASSIS], "after the move of another shape");
    assert_eq!(check_session(&s), Ok(()));
}
