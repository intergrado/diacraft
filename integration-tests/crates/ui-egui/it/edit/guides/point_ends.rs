//! A line's end let go on a guide point in the window (`docs/commands/page.md`): by the Line tool and by a drag of an end of a line that is there. The end of a connector lands on the
//! point and is not held. The pointer is given to egui as a person's would be, and what is checked is the document it changed. Lengths are paper inches.

use egui::Modifiers;
use serde_json::json;

use super::guide_points::{add_point, points, select_guides_by_type};
use super::guides::{page_id, undo};
use super::line_ends::{ends, glued, near_p, parts, steps, the_line};
use crate::edit::text::editing::{at, drag_with, edit_window};
use crate::support::{Rest, button, move_to, run_command};

#[test]
fn a_line_drawn_from_one_guide_point_to_another_is_held_by_both() {
    let mut w = edit_window([1280.0, 900.0]);
    let (first, second) = (add_point(&mut w, 3.0, 4.0), add_point(&mut w, 5.0, 6.0));
    let before = steps(&w);
    run_command(&mut w, "tool.line", json!({}));
    let (from, to) = (at(&w, 3.03, 4.02), at(&w, 5.02, 5.97));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    assert_eq!(glued(&w), json!({"begin": {"guides": [first]}, "end": {"guides": [second]}}), "the window says what the release would hold");
    button(&mut w, to, false);
    w.rest();
    let line = the_line(&w, &[first, second]);
    assert!(near_p(ends(&w, line)[0], (3.0, 4.0)) && near_p(ends(&w, line)[1], (5.0, 6.0)), "{:?}", ends(&w, line));
    assert!(!parts(&w, line, first).is_empty() && !parts(&w, line, second).is_empty(), "each end is held");
    assert_eq!(steps(&w), before + 1, "one step");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_end_dragged_onto_a_guide_point_is_held_and_dragged_off_it_is_free() {
    for (tool, holds) in [("line", true), ("connector", false)] {
        let mut w = edit_window([1280.0, 900.0]);
        let point = add_point(&mut w, 5.0, 6.0);
        run_command(&mut w, &format!("tool.{tool}"), json!({}));
        drag_with(&mut w, (2.0, 3.0), (4.0, 4.5), Modifiers::NONE);
        let line = the_line(&w, &[point]);
        run_command(&mut w, "tool.pointer", json!({}));
        w.state_mut().select(&[line]);
        w.rest();
        let end = ends(&w, line)[1];
        drag_with(&mut w, end, (5.03, 5.98), Modifiers::NONE);
        assert!(near_p(ends(&w, line)[1], (5.0, 6.0)), "{tool}: it lands on the point: {:?}", ends(&w, line));
        assert_eq!(!parts(&w, line, point).is_empty(), holds, "{tool}");
        drag_with(&mut w, (5.0, 6.0), (6.0, 4.0), Modifiers::NONE);
        assert!(parts(&w, line, point).is_empty(), "{tool}: free");
        undo(&mut w);
        assert_eq!(!parts(&w, line, point).is_empty(), holds, "{tool}: one Undo brings back what was");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The Connector tool's end lands on the point too, and stays there when the point is moved.
#[test]
fn a_connector_drawn_onto_a_guide_point_is_not_held() {
    let mut w = edit_window([1280.0, 900.0]);
    let point = add_point(&mut w, 5.0, 6.0);
    run_command(&mut w, "tool.connector", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.02, 5.98), Modifiers::NONE);
    let wire = the_line(&w, &[point]);
    assert!(near_p(ends(&w, wire)[1], (5.0, 6.0)) && parts(&w, wire, point).is_empty(), "{:?}", ends(&w, wire));
    let page = page_id(&w);
    run_command(&mut w, "guide.move", json!({"page": page, "id": point, "x": 7.0, "y": 4.0}));
    assert!(near_p(ends(&w, wire)[1], (5.0, 6.0)), "{:?}", ends(&w, wire));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_guide_point_dragged_takes_the_held_end_along_and_leaves_the_other() {
    let mut w = edit_window([1280.0, 900.0]);
    let point = add_point(&mut w, 5.0, 6.0);
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.02, 5.98), Modifiers::NONE);
    let line = the_line(&w, &[point]);
    let begin = ends(&w, line)[0];
    run_command(&mut w, "tool.pointer", json!({}));
    select_guides_by_type(&mut w);
    let before = steps(&w);
    drag_with(&mut w, (5.0, 6.0), (7.0, 4.0), Modifiers::NONE);
    let (_, x, y) = points(&mut w)[0];
    assert!(near_p(ends(&w, line)[1], (x, y)) && near_p((x, y), (7.0, 4.0)), "{:?} and the point at {x} {y}", ends(&w, line));
    assert!(near_p(ends(&w, line)[0], begin), "{:?}", ends(&w, line));
    assert_eq!(steps(&w), before + 1, "one step");
    let page = page_id(&w);
    run_command(&mut w, "guide.delete", json!({"page": page, "id": point}));
    assert!(near_p(ends(&w, line)[1], (x, y)) && parts(&w, line, point).is_empty(), "it stays when the point goes");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_alt_held_glue_off_or_the_guides_hidden_the_end_stays_free() {
    let mut w = edit_window([1280.0, 900.0]);
    let point = add_point(&mut w, 5.0, 6.0);
    for (what, keys) in [("Alt", Modifiers::ALT), ("the guides hidden", Modifiers::NONE), ("Glue off", Modifiers::NONE)] {
        match what {
            "the guides hidden" => run_command(&mut w, "view.guides", json!({"on": false})),
            "Glue off" => {
                run_command(&mut w, "view.guides", json!({"on": true}));
                run_command(&mut w, "snap.set", json!({"glue": false}));
            }
            _ => {}
        }
        run_command(&mut w, "tool.line", json!({}));
        drag_with(&mut w, (2.0, 3.0), (5.02, 5.98), keys);
        let line = the_line(&w, &[point]);
        assert!(parts(&w, line, point).is_empty(), "{what}");
        undo(&mut w);
    }
}

/// Two lines drawn onto one guide point are both held, though the end of the first is a vertex there. The point takes a drawn end before the path of a line that is nearer.
#[test]
fn lines_drawn_onto_one_guide_point_are_all_held_and_the_path_of_a_line_comes_after_it() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    run_command(&mut w, "snap.set", json!({"snap_geometry": true, "snap_vertices": true, "glue_geometry": true}));
    let point = add_point(&mut w, 5.0, 6.0);
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.02, 5.98), Modifiers::NONE);
    let first = the_line(&w, &[point]);
    drag_with(&mut w, (8.0, 3.0), (5.02, 5.98), Modifiers::NONE);
    let second = the_line(&w, &[point, first]);
    run_command(&mut w, "shape.draw", json!({"page": page, "tool": "line", "points": [[7.0, 4.05], [9.5, 4.05]]}));
    let path = the_line(&w, &[point, first, second]);
    let beside = add_point(&mut w, 8.0, 4.0);
    drag_with(&mut w, (9.0, 2.0), (8.0, 4.04), Modifiers::NONE);
    let third = the_line(&w, &[point, first, second, path, beside]);
    for (line, on, at) in [(first, point, (5.0, 6.0)), (second, point, (5.0, 6.0)), (third, beside, (8.0, 4.0))] {
        assert!(!parts(&w, line, on).is_empty() && near_p(ends(&w, line)[1], at), "held at {at:?}: {:?}", ends(&w, line));
    }
    assert!(parts(&w, third, path).is_empty(), "and not glued to the line");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The end of a line that the point holds is a vertex there. What another tool draws onto it is held by the point as well, and the end of a connector is free.
#[test]
fn an_arc_and_a_stroke_drawn_onto_a_guide_point_that_holds_a_line_are_held_too() {
    for (tool, holds) in [("tool.arc", true), ("tool.freeform", true), ("tool.pencil", true), ("tool.connector", false)] {
        let mut w = edit_window([1280.0, 900.0]);
        // Glue to Connection points would glue the end of the connector to the line.
        run_command(&mut w, "snap.set", json!({"snap_vertices": true, "glue_connection_points": false}));
        let point = add_point(&mut w, 5.0, 6.0);
        run_command(&mut w, "tool.line", json!({}));
        drag_with(&mut w, (2.0, 3.0), (5.02, 5.98), Modifiers::NONE);
        let line = the_line(&w, &[point]);
        w.state_mut().select(&[]);
        run_command(&mut w, tool, json!({}));
        drag_with(&mut w, (8.0, 4.0), (5.03, 5.98), Modifiers::NONE);
        let drawn = the_line(&w, &[point, line]);
        assert!(near_p(ends(&w, drawn)[1], (5.0, 6.0)), "{tool}: {:?}", ends(&w, drawn));
        assert!(!parts(&w, line, point).is_empty() && parts(&w, drawn, point).is_empty() != holds, "{tool}: {:?}", parts(&w, drawn, point));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A vertex that the Line tool snaps to goes before a guide point beside it, and nothing holds the end there.
#[test]
fn a_vertex_beside_a_guide_point_takes_the_end_of_the_line_tool() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    run_command(&mut w, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[5.0, 6.0], [7.0, 7.0]]}));
    let shape = the_line(&w, &[]);
    run_command(&mut w, "snap.set", json!({"snap_vertices": true, "glue_vertices": false, "glue_geometry": false}));
    let point = add_point(&mut w, 5.0, 5.95);
    run_command(&mut w, "tool.line", json!({}));
    drag_with(&mut w, (2.0, 3.0), (4.99, 5.96), Modifiers::NONE);
    let line = the_line(&w, &[shape, point]);
    assert!(near_p(ends(&w, line)[1], (5.0, 6.0)) && parts(&w, line, point).is_empty(), "{:?}", ends(&w, line));
    assert_eq!(w.state().ui_panics(), 0);
}
