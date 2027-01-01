//! The end of a line or a connector on the middle handle of a side is glued there while Glue to Shape handles is ticked, by a point as on an edge. The handles are those of the
//! box of the shape, wherever its path passes. A corner handle takes no line.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use super::{connect, drawn, give_point, glued, let_go, line, only, open_path, own_rows, points};
use crate::draw::shapes::edit::{drop_shape, id_of, num};
use crate::{blank_session, check_session, run, snapshot};

/// The glue of an end to point `point` of shape `id`, as a command answers it.
fn on_point(id: u32, point: u32) -> Json {
    json!({"id": id, "point": point})
}

#[track_caller]
fn assert_end_at(s: &Session, id: u32, x: f64, y: f64) {
    let d = s.document().unwrap();
    let found = (num(d, id, "EndX"), num(d, id, "EndY"));
    assert!((found.0 - x).abs() < 1.0e-6 && (found.1 - y).abs() < 1.0e-6, "{found:?} is not ({x}, {y})");
}

/// A triangle in the box from (2, 4) to (4, 6) in, its point up in the middle: its path passes no middle of the left and the right side of the box.
fn triangle(s: &mut Session) -> u32 {
    let id = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 4.0], [4.0, 4.0]]})));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[4.0, 4.0], [3.0, 6.0]], "continue": id}));
    run(s, "shape.close", json!({"page": 1, "id": id}));
    id
}

#[test]
fn an_end_on_the_middle_handle_of_each_side_is_glued_there_and_goes_with_the_shape() {
    for ((x, y), shares) in [
        ((3.0, 5.5), ("Width*0.5", "Height*1", 0.0, -1.0)),
        ((4.0, 5.0), ("Width*1", "Height*0.5", -1.0, 0.0)),
        ((3.0, 4.5), ("Width*0.5", "Height*0", 0.0, 1.0)),
        ((2.0, 5.0), ("Width*0", "Height*0.5", 1.0, 0.0)),
    ] {
        let (mut s, shape) = drawn();
        only(&mut s, &["glue_handles"]);
        // A line's end, and a connector's at the same handle.
        let ends = [line(&mut s), connect(&mut s, 5.0, json!({"x": 6.0, "y": 7.0}))];
        let before = snapshot(&s);
        for id in ends {
            assert_eq!(let_go(&mut s, id, x + 0.03, y - 0.04), on_point(shape, 0), "at ({x}, {y})");
            assert_end_at(&s, id, x, y);
        }
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 2);
        assert_eq!(points(s.document().unwrap(), shape), [(shares.0.to_owned(), shares.1.to_owned(), shares.2, shares.3)]);
        run(&mut s, "shape.resize", json!({"page": 1, "id": shape, "x": 2.0, "y": 4.5, "width": 3.0, "height": 1.0}));
        for id in ends {
            assert_end_at(&s, id, 2.0 + (x - 2.0) * 1.5, y);
        }
        run(&mut s, "shape.delete", json!({"ids": ends}));
        assert_eq!(own_rows(s.document().unwrap(), shape), Some(0), "the point goes with the last end");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_lines_end_on_a_corner_handle_lands_there_free() {
    let (mut s, shape) = drawn();
    only(&mut s, &["glue_handles"]);
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, 4.03, 5.54), Json::Null);
    assert_end_at(&s, line, 4.0, 5.5);
    assert_eq!(own_rows(s.document().unwrap(), shape), None);
}

#[test]
fn with_a_second_box_ticked_the_rule_of_that_box_holds_at_a_corner_handle_too() {
    for second in ["glue_vertices", "glue_geometry"] {
        let (mut s, shape) = drawn();
        only(&mut s, &["glue_handles", second]);
        let line = line(&mut s);
        assert_eq!(let_go(&mut s, line, 4.03, 5.54), on_point(shape, 0), "{second}");
        assert_end_at(&s, line, 4.0, 5.5);
    }
}

#[test]
fn a_connection_point_at_the_handle_is_taken_and_stays() {
    let (mut s, shape) = drawn();
    let own = give_point(&mut s, shape, (1.0, 0.5), false);
    only(&mut s, &["glue_handles"]);
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, 4.03, 5.04), on_point(shape, own));
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(1));
}

#[test]
fn an_end_beside_the_handles_and_with_the_box_clear_is_free() {
    let (mut s, shape) = drawn();
    let line = line(&mut s);
    only(&mut s, &["glue_handles"]);
    assert_eq!(let_go(&mut s, line, 2.5, 5.52), Json::Null, "between two handles");
    only(&mut s, &["glue_vertices", "glue_connection_points"]);
    assert_eq!(let_go(&mut s, line, 3.0, 5.52), Json::Null);
    assert_eq!(own_rows(s.document().unwrap(), shape), None);
}

/// The handle is that of the box: on a shape whose path does not pass there the point is at the handle, off the path.
#[test]
fn the_point_is_at_the_handle_where_the_path_does_not_pass_there() {
    let mut s = blank_session();
    let shape = triangle(&mut s);
    only(&mut s, &["glue_handles"]);
    let ends = [line(&mut s), connect(&mut s, 5.0, json!({"x": 6.0, "y": 7.0}))];
    for id in ends {
        assert_eq!(let_go(&mut s, id, 1.97, 5.04), on_point(shape, 0));
        assert_end_at(&s, id, 2.0, 5.0);
    }
    assert_eq!(points(s.document().unwrap(), shape), [("Width*0".to_owned(), "Height*0.5".to_owned(), 1.0, 0.0)]);
    // A program names the handle as it names a place of the edge, for a line that it draws too.
    let drawn =
        run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[8.0, 8.0], [4.0, 5.0]], "end": {"id": shape, "x": 4.0, "y": 5.0}}));
    assert_eq!(drawn["end"], on_point(shape, 1));
    assert_end_at(&s, id_of(&drawn), 4.0, 5.0);
}

#[test]
fn an_open_path_and_a_group_have_the_handles_of_their_boxes_too() {
    let mut s = blank_session();
    let path = open_path(&mut s);
    only(&mut s, &["glue_handles"]);
    let first = line(&mut s);
    // The box keeps the angle of the first segment, so the path runs along its top and to its lower right corner, and passes the middle of its left side nowhere.
    let corners = shape_corners(s.document().unwrap(), 1, path).unwrap();
    let left = ((corners[3].0 + corners[0].0) / 2.0, (corners[3].1 + corners[0].1) / 2.0);
    assert_eq!(let_go(&mut s, first, left.0 - 0.03, left.1 + 0.04), on_point(path, 0));
    assert_end_at(&s, first, left.0, left.1);
    assert_eq!(points(s.document().unwrap(), path), [("Width*0".to_owned(), "Height*0.5".to_owned(), 1.0, 0.0)]);
    run(&mut s, "shape.delete", json!({"ids": [first]}));
    assert_eq!(own_rows(s.document().unwrap(), path), Some(0));

    let (mut s, shape) = drawn();
    let other = drop_shape(&mut s, "legacy.rectangle", 7.0, 2.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"page": 1, "ids": [shape, other]})));
    only(&mut s, &["glue_handles"]);
    let corners = shape_corners(s.document().unwrap(), 1, group).unwrap();
    let middle = ((corners[2].0 + corners[3].0) / 2.0, (corners[2].1 + corners[3].1) / 2.0);
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, middle.0 + 0.03, middle.1 + 0.04), on_point(group, 0));
    assert_end_at(&s, line, middle.0, middle.1);
}

#[test]
fn the_handles_of_a_turned_shape_turn_with_it() {
    let (mut s, shape) = drawn();
    run(&mut s, "shape.rotate", json!({"page": 1, "ids": [shape], "angle": 30.0}));
    only(&mut s, &["glue_handles"]);
    let corners = shape_corners(s.document().unwrap(), 1, shape).unwrap();
    let right = ((corners[1].0 + corners[2].0) / 2.0, (corners[1].1 + corners[2].1) / 2.0);
    let line = line(&mut s);
    assert_eq!(let_go(&mut s, line, right.0 + 0.03, right.1 + 0.04), on_point(shape, 0));
    assert_end_at(&s, line, right.0, right.1);
    assert_eq!(points(s.document().unwrap(), shape), [("Width*1".to_owned(), "Height*0.5".to_owned(), -1.0, 0.0)]);
    assert_eq!(glued(s.document().unwrap(), line, "End"), Some((shape, 0)));
}
