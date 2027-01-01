//! With Shape geometry ticked under Glue to the end of a line and that of a connector are glued to a line and to a connector as to the side of a rectangle, drawn there or dragged there.
//! At the end of a line they are not.

use egui::{Modifiers, Pos2, Vec2, vec2};
use serde_json::{Value, json};

use super::end_at_a_line::{P, end_of, is_near, last_shape, made, select, targets, window};
use crate::edit::guides::guides::press_and_drag;
use crate::edit::text::editing::{at, drag_with};
use crate::support::{Rest, Window, button, run_command};

/// Every way an end comes to a place: of a line and of a connector, as it is drawn and dragged later.
const WAYS: [(&str, bool); 4] = [("tool.line", false), ("tool.connector", false), ("tool.line", true), ("tool.connector", true)];
/// What an end is let go on: a slanted line, a straight connector with free ends, and the upper side of a rectangle.
const TARGETS: [&str; 3] = ["slanted line", "connector", "rectangle"];

/// Puts the target `what` on the page. → its `ID`, the place of it above five inches, and the way that is square to it there, a screen point long.
fn put(w: &mut Window, what: &str) -> (u32, P, Vec2) {
    match what {
        "slanted line" => {
            let id = made(w, "shape.draw", json!({"tool": "line", "points": [[2.0, 4.0], [7.0, 6.0]]}));
            (id, (5.0, 5.2), vec2(-2.0, -5.0) / 29.0_f32.sqrt())
        }
        "connector" => (targets(w, true), (5.0, 5.0), vec2(0.0, -1.0)),
        _ => {
            let id = made(w, "shape.draw", json!({"tool": "rectangle", "points": [[2.0, 3.5], [6.5, 5.0]]}));
            (id, (5.0, 5.0), vec2(0.0, -1.0))
        }
    }
}

/// Where an end is taken hold of: a stroke of `tool` begins at (4, 2.5), or the end of a shape of that tool is there already, at (4, 3), to be dragged.
fn hold_of_an_end(w: &mut Window, (tool, dragged): (&str, bool)) -> Pos2 {
    if dragged {
        let shape = if tool == "tool.line" {
            made(w, "shape.draw", json!({"tool": "line", "points": [[3.0, 2.0], [4.0, 3.0]]}))
        } else {
            made(w, "connector.add", json!({"from": {"x": 3.0, "y": 2.0}, "to": {"x": 4.0, "y": 3.0}}))
        };
        select(w, shape);
        w.state().connector_end_point(shape, true).expect("an end handle")
    } else {
        run_command(w, tool, json!({}));
        w.rest();
        at(w, 4.0, 2.5)
    }
}

/// Lets an end go at `to`, drawn or dragged. → its shape and the tip while it was held.
fn let_go(w: &mut Window, way: (&str, bool), to: Pos2) -> (u32, Value) {
    let from = hold_of_an_end(w, way);
    press_and_drag(w, from, to);
    w.step();
    let tip = w.state().window_state()["snapTip"].clone();
    button(w, to, false);
    w.rest();
    let shape = last_shape(w);
    select(w, shape);
    (shape, tip)
}

fn last_step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

#[test]
fn four_pixels_beside_a_line_a_connector_or_a_side_every_end_is_glued_there() {
    for what in TARGETS {
        for way in WAYS {
            let mut w = window(&["snap_geometry", "glue_geometry"]);
            let (target, place, square) = put(&mut w, what);
            let to = at(&w, place.0, place.1) + square * 4.0;
            let (shape, tip) = let_go(&mut w, way, to);
            assert_eq!(tip, json!("Glue to Geometry"), "{way:?} on the {what}");
            let (end, glue) = end_of(&w, shape);
            assert!(is_near(end, place, 0.011) && glue == 2, "{way:?} on the {what}: {end:?}, {glue}");
            if way.0 == "tool.line" || way.1 {
                let step = if way.1 { "Size Object" } else { "Add 1-D Shape" };
                assert_eq!(last_step(&w).as_deref(), Some(step), "{way:?} on the {what}");
            }
            // The end goes along with what it is glued to.
            run_command(&mut w, "shape.move", json!({"ids": [target], "dx": 0.0, "dy": -0.5}));
            w.rest();
            select(&mut w, shape);
            assert!(is_near(end_of(&w, shape).0, (end.0, end.1 - 0.5), 1.0e-3), "{way:?} on the {what}: {:?}", end_of(&w, shape).0);
            // One step more takes the end off, and the point with it.
            for _ in 0..2 {
                run_command(&mut w, "edit.undo", json!({}));
            }
            w.rest();
            let page = w.state().session().document().unwrap().pages.get(0).unwrap();
            assert_eq!(page.connects.len(), 0, "{way:?} on the {what}");
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}

#[test]
fn with_nothing_ticked_under_snap_to_an_end_let_go_right_on_a_line_or_a_connector_is_glued() {
    for what in ["slanted line", "connector"] {
        for way in WAYS {
            let mut w = window(&["glue_geometry"]);
            let (_, place, _) = put(&mut w, what);
            let to = at(&w, place.0, place.1);
            let (shape, tip) = let_go(&mut w, way, to);
            let (end, glue) = end_of(&w, shape);
            assert!(is_near(end, place, 0.011) && glue == 2 && tip == json!("Glue to Geometry"), "{way:?} on the {what}: {end:?}, {glue}, {tip}");
        }
    }
}

/// Five pixels beside the end of the line and five short of it: Shape vertices under Snap to puts the end of a line exactly on it, and Shape geometry under Glue to does not glue it there.
#[test]
fn beside_the_end_of_a_line_the_end_of_another_comes_exactly_on_it_and_is_free() {
    for on in [["snap_vertices", "glue_geometry"].as_slice(), &["snap_geometry", "snap_vertices", "glue_geometry"]] {
        for dragged in [false, true] {
            for by in [vec2(3.0, -4.0), vec2(-5.0, 2.0) * 5.0 / 29.0_f32.sqrt()] {
                let mut w = window(on);
                put(&mut w, "slanted line");
                let to = at(&w, 7.0, 6.0) + by;
                let (shape, tip) = let_go(&mut w, ("tool.line", dragged), to);
                let (end, glue) = end_of(&w, shape);
                assert!(is_near(end, (7.0, 6.0), 1.0e-3) && glue == 0, "{on:?}, dragged {dragged}, {by:?}: {end:?}, {glue}");
                assert_eq!(tip, json!("Snap to Vertex"), "{on:?}, dragged {dragged}, {by:?}");
            }
        }
    }
}

/// The end of an arc and of a stroke comes exactly on the end of the line as that of the Line tool does. That of a connector does so from past the end, and short of it is glued to the path, as with
/// Shape vertices clear.
#[test]
fn beside_the_end_of_a_line_a_stroke_comes_on_it_and_a_connector_is_glued_where_the_path_takes_it() {
    let (past, short) = (vec2(3.0, -4.0), vec2(-5.0, 2.0) * 4.0 / 29.0_f32.sqrt());
    for way in [("tool.arc", false), ("tool.freeform", false), ("tool.pencil", false), ("tool.connector", false), ("tool.connector", true)] {
        for by in [past, short] {
            let mut w = window(&["snap_vertices", "glue_geometry"]);
            put(&mut w, "slanted line");
            let to = at(&w, 7.0, 6.0) + by;
            let pointer = w.state().page_point_at(to).unwrap();
            let (shape, tip) = let_go(&mut w, way, to);
            let (end, glue) = end_of(&w, shape);
            let is_glued = way.0 == "tool.connector" && by == short;
            let (place, made, words) = if is_glued { (pointer, 2, "Glue to Geometry") } else { ((7.0, 6.0), 0, "Snap to Vertex") };
            assert!(is_near(end, place, 1.0e-3) && glue == made, "{way:?}, {by:?}: {end:?} for {place:?}, {glue}");
            assert_eq!(tip, json!(words), "{way:?}, {by:?}");
        }
    }
}

/// Right on the end of the line Shape geometry under Glue to glues nothing, whoever's end it is.
#[test]
fn right_on_the_end_of_a_line_no_end_is_glued() {
    for way in WAYS {
        let mut w = window(&["glue_geometry"]);
        put(&mut w, "connector");
        // Past the end by a screen point: the nearest place of the path is its end.
        let to = at(&w, 7.0, 5.0) + vec2(1.0, 0.0);
        let (shape, tip) = let_go(&mut w, way, to);
        let (end, glue) = end_of(&w, shape);
        assert!(is_near(end, (7.0, 5.0), 0.022) && glue == 0 && tip == Value::Null, "{way:?}: {end:?}, {glue}, {tip}");
    }
}

/// With Alt held nothing pulls the end, and one that is on a line or a connector is glued to it, as one on the side of a shape is.
#[test]
fn with_alt_held_an_end_that_is_on_a_line_is_glued_too() {
    for what in TARGETS {
        for way in WAYS {
            let mut w = window(&["glue_geometry", "snap_geometry"]);
            let (_, place, square) = put(&mut w, what);
            let hold = hold_of_an_end(&mut w, way);
            let (from, to) = (w.state().page_point_at(hold).unwrap(), at(&w, place.0, place.1) + square);
            let to = w.state().page_point_at(to).unwrap();
            drag_with(&mut w, from, to, Modifiers::ALT);
            let shape = last_shape(&w);
            select(&mut w, shape);
            let (end, glue) = end_of(&w, shape);
            assert!(is_near(end, place, 1.0e-3) && glue == 2, "{way:?} on the {what}: {end:?}, {glue}");
        }
    }
}

/// The begin of what is drawn with Alt held is glued as its end is.
#[test]
fn with_alt_held_a_begin_that_is_on_a_line_is_glued_too() {
    for connector in [false, true] {
        for tool in ["tool.line", "tool.connector"] {
            let mut w = window(&["glue_geometry", "snap_geometry"]);
            targets(&mut w, connector);
            run_command(&mut w, tool, json!({}));
            w.rest();
            drag_with(&mut w, (5.0, 4.99), (4.0, 2.5), Modifiers::ALT);
            let shape = last_shape(&w);
            select(&mut w, shape);
            let begin = w.state().page_point_at(w.state().connector_end_point(shape, false).expect("a begin handle")).unwrap();
            let (end, glue) = end_of(&w, shape);
            assert!(is_near(begin, (5.0, 5.0), 1.0e-3) && glue == 2, "{tool} from a connector {connector}: {begin:?}, {glue}");
            assert!(is_near(end, (4.0, 2.5), 1.0e-3), "{tool} from a connector {connector}: {end:?}");
        }
    }
}

/// A connector that hangs on a line takes no end of that line: it is let go there, free.
#[test]
fn the_end_of_a_line_is_not_glued_to_a_connector_that_hangs_on_it() {
    let mut w = window(&["snap_geometry", "glue_geometry"]);
    let line = targets(&mut w, false);
    made(&mut w, "connector.add", json!({"from": {"x": 3.0, "y": 2.0}, "to": {"id": line, "x": 3.0, "y": 5.0}}));
    select(&mut w, line);
    let (from, to) = (w.state().connector_end_point(line, true).expect("an end handle"), at(&w, 3.0, 3.0) + vec2(2.0, 0.0));
    press_and_drag(&mut w, from, to);
    w.step();
    assert_eq!(w.state().window_state()["snapTip"], Value::Null);
    button(&mut w, to, false);
    w.rest();
    let (end, glue) = end_of(&w, line);
    // The connector's own end and its point are all the glue there is.
    assert!(is_near(end, (3.0 + 2.0 / 96.0, 3.0), 0.011) && glue == 2, "{end:?}, {glue}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Of a line and the side of a rectangle that are both in reach the nearer takes the end, drawn or dragged.
#[test]
fn of_a_line_and_a_side_the_nearer_takes_the_end() {
    for way in WAYS {
        for (up, on_the_line) in [(2.0, true), (6.0, false)] {
            let mut w = window(&["glue_geometry"]);
            targets(&mut w, false);
            made(&mut w, "shape.draw", json!({"tool": "rectangle", "points": [[2.5, 5.0 + 8.0 / 96.0], [6.5, 7.0]]}));
            let to = at(&w, 5.0, 5.0) - vec2(0.0, up);
            let (shape, _) = let_go(&mut w, way, to);
            let (end, glue) = end_of(&w, shape);
            let y = if on_the_line { 5.0 } else { 5.0 + 8.0 / 96.0 };
            assert!(is_near(end, (5.0, y), 0.005) && glue == 2, "{way:?}, {up} up: {end:?}, {glue}");
        }
    }
}
