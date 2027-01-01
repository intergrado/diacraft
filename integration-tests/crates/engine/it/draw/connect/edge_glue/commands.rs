//! An end that a command lets go on the edge of a shape: `{id, x, y}`, and `{x, y}` with `snap` while Glue to Shape geometry is ticked.

use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use serde_json::{Value as Json, json};

use super::{cell, connect, drawn, formula, glued, own_rows, point_glue, points};
use crate::draw::shapes::edit::{drop_shape, id_of, num};
use crate::{blank_session, check_session, run, snapshot};

const NEAR: f64 = 1.0e-6;

/// Ticks Glue to Shape geometry, which a new drawing has clear.
fn tick(s: &mut Session) {
    run(s, "snap.set", json!({"glue_geometry": true}));
}

fn end(s: &Session, id: u32) -> (f64, f64) {
    let d = s.document().unwrap();
    (num(d, id, "EndX"), num(d, id, "EndY"))
}

#[track_caller]
fn assert_at(found: (f64, f64), wanted: (f64, f64)) {
    assert!((found.0 - wanted.0).abs() < NEAR && (found.1 - wanted.1).abs() < NEAR, "{found:?} is not {wanted:?}");
}

/// The one point of a rectangle a quarter of the way along its top, as the reference writes it.
fn quarter_of_the_top() -> Vec<(String, String, f64, f64)> {
    vec![("Width*0.25".to_owned(), "Height*1".to_owned(), 0.0, -1.0)]
}

#[test]
fn an_end_on_the_top_edge_makes_a_point_as_shares_of_the_box_and_is_glued_to_it() {
    let (mut s, shape) = drawn();
    let before = snapshot(&s);
    let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"id": shape, "x": 2.5, "y": 5.5}}));
    assert_eq!(made["end"], json!({"id": shape, "point": 0}));
    let (line, d) = (id_of(&made), s.document().unwrap());
    assert_eq!(points(d, shape), quarter_of_the_top());
    assert_eq!((formula(d, line, &cell("EndX")), formula(d, line, &cell("EndY"))), (point_glue(shape, 1), point_glue(shape, 1)));
    assert_at(end(&s, line), (2.5, 5.5));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "the point comes in the step of the connector");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    check_session(&s).unwrap();
}

#[test]
fn a_place_beside_the_edge_goes_to_the_edge_nearest_it() {
    let (mut s, shape) = drawn();
    for (place, wanted) in [((2.5, 5.2), (2.5, 5.5)), ((2.5, 6.4), (2.5, 5.5)), ((3.9, 4.8), (4.0, 4.8)), ((9.0, 4.7), (4.0, 4.7))] {
        let line = connect(&mut s, 1.0, json!({"id": shape, "x": place.0, "y": place.1}));
        assert_at(end(&s, line), wanted);
        run(&mut s, "shape.delete", json!({"ids": [line]}));
    }
}

#[test]
fn a_free_end_that_snaps_onto_the_edge_is_glued_there_only_while_the_box_is_ticked() {
    let snapped = |s: &mut Session| {
        run(s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"x": 2.5, "y": 5.53}, "snap": {"zoom": 100.0}}))
    };
    let (mut s, shape) = drawn();
    let made = snapped(&mut s);
    assert_eq!(made["end"], Json::Null, "a new drawing has the box clear");
    assert_eq!(own_rows(s.document().unwrap(), shape), None, "and the shape is as it was");

    let (mut s, shape) = drawn();
    tick(&mut s);
    let made = snapped(&mut s);
    assert_eq!(made["end"], json!({"id": shape, "point": 0}), "{made}");
    assert_eq!(points(s.document().unwrap(), shape), quarter_of_the_top());
    // Past the pull of an outline (8 points on the screen) the end is free, and with the Glue switch off as well.
    let far = run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"x": 3.5, "y": 5.7}, "snap": {"zoom": 100.0}}));
    assert_eq!(far["end"], Json::Null);
    run(&mut s, "snap.set", json!({"glue": false}));
    assert_eq!(snapped(&mut s)["end"], Json::Null);
}

#[test]
fn a_connection_point_within_reach_wins_over_the_edge() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "legacy.rectangle", 3.0, 5.0);
    tick(&mut s);
    let top = connection_points(s.document().unwrap(), 1, shape).into_iter().max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    let before = points(s.document().unwrap(), shape);
    let made = run(
        &mut s,
        "connector.add",
        json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"x": top.x + 0.05, "y": top.y}, "snap": {"zoom": 100.0}}),
    );
    assert_eq!(made["end"], json!({"id": shape, "point": top.index}));
    assert_eq!(points(s.document().unwrap(), shape), before);
}

#[test]
fn the_end_keeps_its_place_through_a_resize_and_a_turn() {
    let (mut s, shape) = drawn();
    let line = connect(&mut s, 1.0, json!({"id": shape, "x": 2.5, "y": 5.5}));
    run(&mut s, "shape.resize", json!({"page": 1, "id": shape, "x": 2.0, "y": 4.5, "width": 4.0, "height": 1.0}));
    assert_eq!(points(s.document().unwrap(), shape), quarter_of_the_top());
    assert_at(end(&s, line), (3.0, 5.5));
    run(&mut s, "shape.rotate", json!({"page": 1, "ids": [shape], "angle": 30.0}));
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    assert_at(end(&s, line), (4.0 - cos - 0.5 * sin, 5.0 - sin + 0.5 * cos));
    assert_eq!(points(s.document().unwrap(), shape), quarter_of_the_top());
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_at(end(&s, line), (2.5, 5.5));
}

#[test]
fn a_second_end_at_the_place_takes_the_same_point_and_the_point_goes_with_the_last() {
    let (mut s, shape) = drawn();
    let first = connect(&mut s, 1.0, json!({"id": shape, "x": 2.5, "y": 5.5}));
    let second = connect(&mut s, 5.0, json!({"id": shape, "x": 2.5, "y": 5.5}));
    let d = s.document().unwrap();
    assert_eq!(points(d, shape).len(), 1);
    assert_eq!((glued(d, first, "End"), glued(d, second, "End")), (Some((shape, 0)), Some((shape, 0))));
    let before = snapshot(&s);
    run(&mut s, "shape.delete", json!({"ids": [first, second]}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn an_end_moved_along_the_edge_leaves_no_point_behind() {
    let (mut s, shape) = drawn();
    let line = connect(&mut s, 1.0, json!({"id": shape, "x": 2.5, "y": 5.5}));
    let moved = run(&mut s, "connector.reconnect", json!({"page": 1, "id": line, "end": "end", "target": {"id": shape, "x": 4.0, "y": 4.75}}));
    assert_eq!(moved["end"]["id"], json!(shape));
    let d = s.document().unwrap();
    assert_eq!(points(d, shape), [("Width*1".to_owned(), "Height*0.25".to_owned(), -1.0, 0.0)]);
    assert_eq!(glued(d, line, "End"), Some((shape, 0)), "the place it left is gone, and the new one has its number");
    assert_eq!(formula(d, line, &cell("EndY")), point_glue(shape, 1));
    assert_at(end(&s, line), (4.0, 4.75));
}

#[test]
fn a_connector_glued_elsewhere_comes_to_the_edge_with_snap() {
    let (mut s, shape) = drawn();
    let other = drop_shape(&mut s, "legacy.rectangle", 8.0, 3.0);
    tick(&mut s);
    let line = connect(&mut s, 1.0, json!({"id": other}));
    let moved =
        run(&mut s, "connector.reconnect", json!({"page": 1, "id": line, "end": "end", "target": {"x": 2.5, "y": 5.47}, "snap": {"zoom": 100.0}}));
    assert_eq!(moved["end"], json!({"id": shape, "point": 0}));
    assert_eq!(points(s.document().unwrap(), shape), quarter_of_the_top());
}

#[test]
fn a_connector_of_a_master_is_glued_to_the_edge_as_the_plain_one_is() {
    let (mut s, shape) = drawn();
    let made = run(
        &mut s,
        "connector.add",
        json!({"page": 1, "stencil": "uml-class", "master": "uml-class.association", "from": {"x": 1.0, "y": 8.0}, "to": {"id": shape, "x": 2.5, "y": 5.5}}),
    );
    assert_eq!(made["end"], json!({"id": shape, "point": 0}));
    assert_eq!(points(s.document().unwrap(), shape), quarter_of_the_top());
}

#[test]
fn a_drawn_line_is_glued_to_the_edge_at_either_end_in_the_step_that_draws_it() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "legacy.rectangle", 3.0, 5.0);
    let of_master = points(s.document().unwrap(), shape).len();
    let (w, h) = (num(s.document().unwrap(), shape, "Width"), num(s.document().unwrap(), shape, "Height"));
    let place = (3.0 + 0.25 * w, 5.0 + 0.5 * h);
    let before = snapshot(&s);
    for (tool, key, at) in [("line", "end", 1), ("arc", "begin", 0)] {
        let mut stroke = json!({"page": 1, "tool": tool, "points": [[1.0, 7.0], [place.0, place.1]]});
        if at == 0 {
            stroke["points"] = json!([[place.0, place.1], [1.0, 7.0]]);
        }
        stroke[key] = json!({"id": shape, "x": place.0, "y": place.1});
        let made = run(&mut s, "shape.draw", stroke);
        assert_eq!(made[key], json!({"id": shape, "point": of_master}), "the point comes after the {of_master} of the master");
        let line = id_of(&made);
        assert_eq!(glued(s.document().unwrap(), line, if at == 0 { "Begin" } else { "End" }), Some((shape, u32::try_from(of_master).unwrap())));
        assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Add 1-D Shape"));
        assert_eq!(points(s.document().unwrap(), shape).last().unwrap().0, "Width*0.75");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "one step");
    }
}

#[test]
fn both_ends_at_one_place_of_an_edge_are_refused_in_words() {
    let (mut s, shape) = drawn();
    let before = snapshot(&s);
    let place = json!({"id": shape, "x": 2.5, "y": 5.5});
    let refused = s.execute("connector.add", &json!({"page": 1, "from": place, "to": place})).unwrap_err().to_string();
    assert!(refused.contains("no length"), "{refused}");
    assert_eq!(snapshot(&s).document, before.document);
    let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": place, "to": {"x": 6.0, "y": 7.0}})));
    let refused = s.execute("connector.reconnect", &json!({"page": 1, "id": line, "end": "end", "target": place})).unwrap_err().to_string();
    assert!(refused.contains("no length"), "{refused}");
}

#[test]
fn the_place_on_an_ellipse_is_on_the_curve_and_faces_into_it() {
    let mut s = blank_session();
    let shape = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[2.0, 4.0], [6.0, 6.0]]})));
    let line = connect(&mut s, 9.0, json!({"id": shape, "x": 5.6, "y": 5.9}));
    let on_curve = |s: &Session, a: f64, b: f64| {
        let (x, y) = end(s, line);
        assert!((((x - 4.0) / a).powi(2) + ((y - 5.0) / b).powi(2) - 1.0).abs() < 1.0e-8, "({x}, {y}) is on the curve");
        (x - 4.0, y - 5.0)
    };
    let (x, y) = on_curve(&s, 2.0, 1.0);
    assert!(x > 1.0 && y > 0.3, "near where the end was let go: ({x}, {y})");
    let (_, _, dx, dy) = points(s.document().unwrap(), shape).pop().unwrap();
    // The way across the curve there is along (x / a², y / b²), and into the ellipse against it.
    let (nx, ny) = (x / 4.0, y);
    let length = nx.hypot(ny);
    assert_at((dx, dy), (-nx / length, -ny / length));
    run(&mut s, "shape.resize", json!({"page": 1, "id": shape, "x": 3.0, "y": 3.5, "width": 2.0, "height": 3.0}));
    on_curve(&s, 1.0, 1.5);
}

#[test]
fn a_turned_and_flipped_shape_in_a_group_has_the_place_that_was_asked_for() {
    let (mut s, shape) = drawn();
    run(&mut s, "shape.rotate", json!({"page": 1, "ids": [shape], "angle": 30.0}));
    run(&mut s, "shape.flip", json!({"page": 1, "ids": [shape], "axis": "horizontal"}));
    let other = drop_shape(&mut s, "legacy.rectangle", 7.0, 2.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"page": 1, "ids": [shape, other]})));
    run(&mut s, "shape.rotate", json!({"page": 1, "ids": [group], "angle": 15.0}));
    // A quarter of the way along the edge between two corners of the shape, as they stand on the page.
    let corners = diacraft_engine::draw::shape_corners(s.document().unwrap(), 1, shape).unwrap();
    for side in 0..4 {
        let (a, b) = (corners[side], corners[(side + 1) % 4]);
        let place = (a.0 + (b.0 - a.0) * 0.25, a.1 + (b.1 - a.1) * 0.25);
        let line = connect(&mut s, 1.0, json!({"id": shape, "x": place.0, "y": place.1}));
        assert_at(end(&s, line), place);
        let shares = points(s.document().unwrap(), shape).pop().unwrap();
        let wanted = [("Width*0.25", "Height*0"), ("Width*1", "Height*0.25"), ("Width*0.75", "Height*1"), ("Width*0", "Height*0.75")][side];
        assert_eq!((shares.0.as_str(), shares.1.as_str()), wanted);
        run(&mut s, "shape.delete", json!({"ids": [line]}));
        assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
    }
}

#[test]
fn locks_do_not_bar_the_glue_and_a_layer_does_by_its_glue_box_alone() {
    let (mut s, shape) = drawn();
    run(&mut s, "shape.protect", json!({"page": 1, "ids": [shape], "locks": {"width": true, "height": true, "format": true, "select": true}}));
    run(&mut s, "layer.add", json!({"name": "Walls"}));
    run(&mut s, "layer.assign", json!({"ids": [shape], "layers": ["Walls"]}));
    run(&mut s, "layer.set", json!({"layer": "Walls", "lock": true}));
    let line = connect(&mut s, 1.0, json!({"id": shape, "x": 2.5, "y": 5.5}));
    assert_eq!(points(s.document().unwrap(), shape), quarter_of_the_top());
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));

    run(&mut s, "layer.set", json!({"layer": "Walls", "glue": false}));
    tick(&mut s);
    let before = snapshot(&s);
    let refused = s.execute("connector.add", &json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"id": shape, "x": 2.5, "y": 5.5}})).unwrap_err();
    assert!(refused.to_string().contains("Walls"), "{refused}");
    assert_eq!(snapshot(&s).document, before.document);
    let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"x": 2.5, "y": 5.53}, "snap": {"zoom": 100.0}}));
    assert_eq!(made["end"], Json::Null);
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
}

#[test]
fn a_shape_that_draws_no_edge_is_refused_in_words() {
    let (mut s, shape) = drawn();
    let other = drop_shape(&mut s, "legacy.rectangle", 7.0, 2.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"page": 1, "ids": [shape, other]})));
    let refused = s.execute("connector.add", &json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"id": group, "x": 2.5, "y": 5.5}})).unwrap_err();
    assert!(refused.to_string().contains("draws no edge"), "{refused}");
}

#[test]
fn a_container_takes_an_end_on_its_edge_though_it_takes_none_as_a_whole() {
    let (mut s, shape) = drawn();
    let container = id_of(&run(&mut s, "container.add", json!({"page": 1, "ids": [shape]})));
    let corners = diacraft_engine::draw::shape_corners(s.document().unwrap(), 1, container).unwrap();
    let place = ((corners[0].0 + 3.0 * corners[1].0) / 4.0, corners[0].1);
    let line = connect(&mut s, 1.0, json!({"id": container, "x": place.0, "y": place.1}));
    assert_eq!(glued(s.document().unwrap(), line, "End").map(|(id, _)| id), Some(container));
    assert_at(end(&s, line), place);
}

#[test]
fn a_page_with_a_drawing_scale_takes_the_place_in_paper_inches() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "in", "drawing": 4, "drawing_unit": "ft"}));
    let shape = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 4.5], [4.0, 5.5]]})));
    connect(&mut s, 1.0, json!({"id": shape, "x": 2.5, "y": 5.5}));
    let d = s.document().unwrap();
    assert_eq!(points(d, shape), quarter_of_the_top());
    let (made, k) = (connection_points(d, 1, shape).pop().unwrap(), diacraft_engine::draw::units_per_inch(d, 1));
    assert!((k - 48.0).abs() < NEAR, "{k}");
    assert_at((made.x / k, made.y / k), (2.5, 5.5));
}
