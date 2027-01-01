//! The end of a drawn line that snaps onto a vertex of a shape is glued there while Glue to Shape vertices is ticked, by a point as on an edge. What a connector's end does is in `corners.rs`.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{drawn, give_point, glued, let_go, line, own_rows, points};
use crate::draw::shapes::edit::{id_of, num};
use crate::{blank_session, check_session, run, snapshot};

/// Ticks Glue to Shape vertices alone of the two that make a point.
fn tick(s: &mut Session) {
    run(s, "snap.set", json!({"glue_vertices": true, "glue_geometry": false}));
}

#[test]
fn a_lines_end_on_a_corner_makes_a_point_there_that_goes_with_the_shape_and_with_the_line() {
    let (mut s, shape) = drawn();
    tick(&mut s);
    let line = line(&mut s);
    let before = snapshot(&s);
    assert_eq!(let_go(&mut s, line, 4.03, 5.54), json!({"id": shape, "point": 0}));
    let made = points(s.document().unwrap(), shape);
    assert_eq!((made.len(), made[0].0.as_str(), made[0].1.as_str()), (1, "Width*1", "Height*1"));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "shape.resize", json!({"page": 1, "id": shape, "x": 2.0, "y": 4.5, "width": 4.0, "height": 2.0}));
    let d = s.document().unwrap();
    assert!((num(d, line, "EndX") - 6.0).abs() < 1.0e-6 && (num(d, line, "EndY") - 6.5).abs() < 1.0e-6, "the line goes along");
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
    check_session(&s).unwrap();
}

#[test]
fn a_point_that_a_person_put_on_the_corner_is_taken_and_stays() {
    let (mut s, shape) = drawn();
    let own = give_point(&mut s, shape, (1.0, 1.0), false);
    run(&mut s, "snap.set", json!({"glue_vertices": true, "glue_connection_points": false}));
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, 4.03, 5.54), json!({"id": shape, "point": own}));
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(1));
}

#[test]
fn with_shape_geometry_alone_a_lines_end_is_glued_to_the_middle_of_a_side() {
    let (mut s, shape) = drawn();
    run(&mut s, "snap.set", json!({"glue_vertices": false, "glue_geometry": true}));
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, 3.0, 5.54), json!({"id": shape, "point": 0}));
    assert_eq!(points(s.document().unwrap(), shape), [("Width*0.5".to_owned(), "Height*1".to_owned(), 0.0, -1.0)]);
}

#[test]
fn a_lines_end_is_free_away_from_a_corner_and_while_the_box_is_clear() {
    let (mut s, shape) = drawn();
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, 4.03, 5.54), Json::Null, "the box is clear at first");
    tick(&mut s);
    assert_eq!(let_go(&mut s, line, 3.0, 5.54), Json::Null, "the middle of a side is no vertex");
    assert_eq!(own_rows(s.document().unwrap(), shape), None);
}

#[test]
fn a_closed_curve_has_no_vertex() {
    let mut s = blank_session();
    let ellipse = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[2.0, 4.0], [6.0, 6.0]]})));
    tick(&mut s);
    let line = line(&mut s);
    // The four places where the curve is level or upright are joins of the pieces it is drawn by, and no corner that a person sees.
    for (x, y) in [(6.02, 5.0), (4.0, 6.02), (1.98, 5.0), (4.0, 3.98)] {
        assert_eq!(let_go(&mut s, line, x, y), Json::Null, "at ({x}, {y})");
    }
    assert_eq!(own_rows(s.document().unwrap(), ellipse), None);
}

#[test]
fn the_ends_of_an_open_path_and_the_vertex_between_two_segments_are_vertices() {
    for vertex in [(2.0, 2.0), (4.0, 3.0), (6.0, 2.0)] {
        let mut s = blank_session();
        let path = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 2.0], [4.0, 3.0]]})));
        run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[4.0, 3.0], [6.0, 2.0]], "continue": path}));
        tick(&mut s);
        let line = line(&mut s);
        let_go(&mut s, line, vertex.0, vertex.1 + 0.04);
        let d = s.document().unwrap();
        assert_eq!(glued(d, line, "End").map(|(id, _)| id), Some(path), "at {vertex:?}");
        assert!((num(d, line, "EndX") - vertex.0).abs() < 1.0e-6 && (num(d, line, "EndY") - vertex.1).abs() < 1.0e-6, "at {vertex:?}");
    }
}

#[test]
fn with_shape_geometry_ticked_too_a_place_that_is_no_vertex_is_a_place_of_the_edge() {
    let mut s = blank_session();
    let ellipse = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[2.0, 4.0], [6.0, 6.0]]})));
    run(&mut s, "snap.set", json!({"glue_vertices": true, "glue_geometry": true}));
    // The snap calls the top of the curve a vertex, since a piece of it ends there.
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, 4.0, 6.02), json!({"id": ellipse, "point": 0}));
}
