//! The end of a connector on a corner of a shape: with Shape vertices ticked under Glue to it is glued to a point there, as the end of a line is. With that box clear and any
//! other ticked it takes the whole of the shape, and no point is made.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{connect, drawn, glued, let_go, line, only, open_path, own_rows, points};
use crate::draw::shapes::edit::{id_of, num};
use crate::{blank_session, check_session, run};

/// The boxes under Glue to but Shape vertices.
const OTHERS: [&str; 4] = ["glue_guides", "glue_handles", "glue_connection_points", "glue_geometry"];
/// Every box under Glue to.
const BOXES: [&str; 5] = ["glue_guides", "glue_handles", "glue_vertices", "glue_connection_points", "glue_geometry"];

/// A new connector from (1, 8) in let go at (`x`, `y`) in with the pull of the snap. → what its end is glued to.
fn add(s: &mut Session, x: f64, y: f64) -> Json {
    run(s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"x": x, "y": y}, "snap": {"zoom": 100.0}}))["end"].clone()
}

/// The whole of shape `id`, as a command answers it.
fn whole(id: u32) -> Json {
    json!({"id": id, "point": null})
}

/// The one connection point that shape `id` has, at its corner.
fn on_corner(id: u32) -> Json {
    json!({"id": id, "point": 0})
}

#[test]
fn a_connectors_end_on_a_corner_takes_the_whole_shape_with_any_box_but_shape_vertices() {
    for ticked in OTHERS.iter().map(std::slice::from_ref).chain([OTHERS.as_slice()]) {
        let (mut s, shape) = drawn();
        only(&mut s, ticked);
        assert_eq!(add(&mut s, 4.02, 5.53), whole(shape), "{ticked:?}");
        let moved = connect(&mut s, 5.0, json!({"x": 6.0, "y": 7.0}));
        assert_eq!(let_go(&mut s, moved, 4.02, 5.53), whole(shape), "{ticked:?}");
        let d = s.document().unwrap();
        assert_eq!(own_rows(d, shape), None, "{ticked:?}: no point is made");
        let (x, y) = (num(d, moved, "EndX"), num(d, moved, "EndY"));
        let on_box = ((x - 2.0).abs().min((x - 4.0).abs()) < 1.0e-6 && (4.5..=5.5).contains(&y))
            || ((y - 4.5).abs().min((y - 5.5).abs()) < 1.0e-6 && (2.0..=4.0).contains(&x));
        assert!(on_box, "{ticked:?}: the end is on a side of the shape: ({x}, {y})");
        check_session(&s).unwrap();
    }
}

#[test]
fn with_shape_vertices_ticked_a_connectors_end_is_glued_to_the_corner_as_a_lines_is() {
    for ticked in [["glue_vertices"].as_slice(), &BOXES] {
        let (mut s, shape) = drawn();
        only(&mut s, ticked);
        assert_eq!(add(&mut s, 4.02, 5.53), on_corner(shape), "{ticked:?}");
        let ends = [connect(&mut s, 5.0, json!({"x": 6.0, "y": 7.0})), line(&mut s)];
        for id in ends {
            assert_eq!(let_go(&mut s, id, 4.02, 5.53), on_corner(shape), "{ticked:?}");
        }
        let made = points(s.document().unwrap(), shape);
        assert_eq!((made.len(), made[0].0.as_str(), made[0].1.as_str()), (1, "Width*1", "Height*1"), "{ticked:?}: one point for all of them");
        run(&mut s, "shape.resize", json!({"page": 1, "id": shape, "x": 2.0, "y": 4.5, "width": 3.0, "height": 1.0}));
        let d = s.document().unwrap();
        for id in ends {
            assert!((num(d, id, "EndX") - 5.0).abs() < 1.0e-6 && (num(d, id, "EndY") - 5.5).abs() < 1.0e-6, "{ticked:?}: the end follows");
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn shape_vertices_reaches_a_connector_as_far_as_a_line_by_the_strength_of_points() {
    let (mut s, shape) = drawn();
    only(&mut s, &["glue_vertices"]);
    for id in [connect(&mut s, 5.0, json!({"x": 6.0, "y": 7.0})), line(&mut s)] {
        // 12 pixels from the corner, then 9.
        assert_eq!(let_go(&mut s, id, 4.12, 5.5), Json::Null);
        assert_eq!(let_go(&mut s, id, 4.09, 5.5), on_corner(shape));
    }
}

/// The corner of the box of an ellipse is a handle and no vertex, so Shape vertices has nothing to glue there and Shape handles gives a connector the whole.
#[test]
fn a_corner_handle_that_is_no_vertex_gives_a_connector_the_whole_shape_with_shape_vertices_ticked_too() {
    let mut s = blank_session();
    let shape = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[2.0, 4.0], [6.0, 6.0]]})));
    only(&mut s, &["glue_vertices", "glue_handles"]);
    assert_eq!(add(&mut s, 6.03, 6.04), whole(shape));
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, 6.03, 6.04), Json::Null);
    assert_eq!(own_rows(s.document().unwrap(), shape), None);
}

#[test]
fn with_no_box_ticked_or_the_glue_switch_off_a_connectors_end_on_a_corner_is_free() {
    let (mut s, shape) = drawn();
    only(&mut s, &[]);
    assert_eq!(add(&mut s, 4.02, 5.53), Json::Null);
    only(&mut s, &BOXES);
    run(&mut s, "snap.set", json!({"glue": false}));
    assert_eq!(add(&mut s, 4.02, 5.53), Json::Null);
    assert_eq!(own_rows(s.document().unwrap(), shape), None);
}

#[test]
fn a_box_that_pulls_no_end_takes_a_connector_at_the_corner_alone() {
    let (mut s, shape) = drawn();
    only(&mut s, &["glue_connection_points"]);
    // 7 pixels from the corner, on an edge, and inside the shape.
    for (x, y) in [(4.05, 5.55), (3.0, 5.5), (3.0, 5.0)] {
        assert_eq!(add(&mut s, x, y), Json::Null, "({x}, {y})");
    }
    only(&mut s, &["glue_handles"]);
    assert_eq!(add(&mut s, 4.05, 5.55), whole(shape), "a box that pulls it there does so from as far as it pulls");
}

#[test]
fn a_connectors_end_on_an_edge_is_at_the_corner_within_five_pixels_of_it() {
    let (mut s, shape) = drawn();
    only(&mut s, &["glue_geometry"]);
    // 4 pixels along the top from the corner, then 10.
    assert_eq!(add(&mut s, 3.96, 5.53), whole(shape));
    assert_eq!(add(&mut s, 3.9, 5.53), json!({"id": shape, "point": 0}));
    assert_eq!(points(s.document().unwrap(), shape), [("Width*0.95".to_owned(), "Height*1".to_owned(), 0.0, -1.0)]);
}

#[test]
fn a_lines_end_on_a_corner_has_a_point_there_with_shape_geometry_too() {
    for ticked in ["glue_geometry", "glue_vertices"] {
        let (mut s, shape) = drawn();
        only(&mut s, &[ticked]);
        let line = line(&mut s);
        assert_eq!(let_go(&mut s, line, 4.03, 5.54), json!({"id": shape, "point": 0}), "{ticked}");
        let made = points(s.document().unwrap(), shape);
        assert_eq!((made.len(), made[0].0.as_str(), made[0].1.as_str()), (1, "Width*1", "Height*1"), "{ticked}");
    }
}

#[test]
fn a_program_that_names_the_corner_gets_for_a_connector_what_the_box_of_the_drawing_says_and_a_point_for_a_line() {
    let (mut s, shape) = drawn();
    let corner = json!({"id": shape, "x": 4.0, "y": 5.5});
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": corner, "to": {"x": 8.0, "y": 8.0}})));
    assert_eq!(glued(s.document().unwrap(), connector, "Begin"), None, "at no point");
    let moved = run(&mut s, "connector.reconnect", json!({"page": 1, "id": connector, "end": "begin", "target": corner}));
    assert_eq!(moved["begin"], whole(shape));
    assert_eq!(own_rows(s.document().unwrap(), shape), None);

    let line = line(&mut s);
    let moved = run(&mut s, "connector.reconnect", json!({"page": 1, "id": line, "end": "end", "target": corner}));
    assert_eq!(moved["end"], json!({"id": shape, "point": 0}));
    let drawn = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 1.0], [4.0, 5.5]], "end": corner}));
    assert_eq!(drawn["end"], json!({"id": shape, "point": 0}), "the point that is there");

    // With Shape vertices ticked, and the Glue switch off as well, which holds for no end that a program names.
    run(&mut s, "snap.set", json!({"glue_vertices": true, "glue": false}));
    let moved = run(&mut s, "connector.reconnect", json!({"page": 1, "id": connector, "end": "begin", "target": corner}));
    assert_eq!(moved["begin"], on_corner(shape));
    let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 8.0, "y": 1.0}, "to": corner}));
    assert_eq!(made["end"], on_corner(shape));
}

#[test]
fn a_container_takes_no_glue_as_a_whole_so_its_corner_is_a_place_of_its_edge() {
    let (mut s, shape) = drawn();
    let container = id_of(&run(&mut s, "container.add", json!({"page": 1, "ids": [shape]})));
    let corner = diacraft_engine::draw::shape_corners(s.document().unwrap(), 1, container).unwrap()[2];
    let line = connect(&mut s, 1.0, json!({"id": container, "x": corner.0, "y": corner.1}));
    assert_eq!(glued(s.document().unwrap(), line, "End").map(|(id, _)| id), Some(container));
    only(&mut s, &["glue_handles"]);
    assert_eq!(add(&mut s, corner.0 + 0.03, corner.1 + 0.04), Json::Null, "with Shape handles alone the end is free");
    only(&mut s, &["glue_vertices"]);
    assert_eq!(add(&mut s, corner.0 + 0.03, corner.1 + 0.04)["id"], json!(container), "and with Shape vertices it is on the corner");
}

#[test]
fn a_connectors_end_on_a_vertex_of_an_open_path_is_at_that_place_of_the_path() {
    let mut s = blank_session();
    let path = open_path(&mut s);
    only(&mut s, &["glue_vertices"]);
    let connector = connect(&mut s, 1.0, json!({"x": 6.0, "y": 7.0}));
    let_go(&mut s, connector, 4.0, 3.04);
    let d = s.document().unwrap();
    assert_eq!(glued(d, connector, "End").map(|(id, _)| id), Some(path));
    assert!((num(d, connector, "EndX") - 4.0).abs() < 1.0e-6 && (num(d, connector, "EndY") - 3.0).abs() < 1.0e-6);
    // A path has no whole for the other boxes to give.
    only(&mut s, &["glue_guides", "glue_connection_points"]);
    let other = connect(&mut s, 5.0, json!({"x": 6.0, "y": 7.0}));
    assert_eq!(let_go(&mut s, other, 6.0, 2.03), Json::Null);
}
