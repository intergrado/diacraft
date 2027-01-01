//! Drawing tools, the dynamic grid and the alignment box in the window: with the dynamic grid on and every box of Snap to clear, the corner of a rectangle
//! being drawn and the end of a level line stay where the pointer is and no line shows; a drawn corner meets no level of another shape whichever box is ticked.

use diacraft_engine::snap::OPTIONS;
use serde_json::{Map, Value, json};

use crate::edit::text::editing::{at, edit_window, frame_of, shape_ids};
use crate::support::{Rest, Window, button, move_to, run_command};

/// The screen points of an inch at 100%.
const PPI: f64 = 96.0;

/// The levels of the shape: its top side, middle and bottom side.
const LEVELS: [f64; 3] = [5.5, 6.0, 6.5];

/// How far off a level the rectangle's upper corner is let go, in screen pixels.
const OFFSETS: [f64; 4] = [3.0, 6.0, 10.0, 15.0];

/// The six boxes of Snap to that concern another shape's places and lines.
const SNAP_BOXES: [&str; 6] = ["alignment_box", "snap_handles", "snap_extensions", "snap_geometry", "snap_vertices", "snap_connection_points"];

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 2.0e-3
}

/// Snap and the dynamic grid on, every other option off.
fn dynamic_grid_only(w: &mut Window) {
    let options: Map<String, Value> = OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "dynamic_grid")))).collect();
    run_command(w, "snap.set", Value::Object(options));
}

/// Snap on, every other option off but the box `alone`, if one, and the default kinds of Shape extensions beside that box.
fn snap_box_only(w: &mut Window, alone: Option<&str>) {
    let options: Map<String, Value> = OPTIONS
        .iter()
        .map(|o| {
            let on =
                o.name == "snap" || Some(o.name) == alone || (alone == Some("snap_extensions") && matches!(o.name, "ext_centre_axes" | "ext_linear"));
            (o.name.to_owned(), json!(on))
        })
        .collect();
    run_command(w, "snap.set", Value::Object(options));
}

/// A window on a page with a rectangle 2 by 1 inch with its middle at (3, 6), with the dynamic grid alone on.
fn window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 5.5], [4.0, 6.5]]}));
    dynamic_grid_only(&mut w);
    w
}

/// A press at `from`, the pointer taken to `to` in five steps with the button still down.
fn press_and_drag_to(w: &mut Window, from: (f64, f64), to: (f64, f64)) {
    let (a, b) = (at(w, from.0, from.1), at(w, to.0, to.1));
    for _ in 0..3 {
        move_to(w, a);
    }
    button(w, a, true);
    for step in 1..=5 {
        move_to(w, a + (b - a) * (step as f32 / 5.0));
    }
    w.step();
}

/// The drag in progress shows no line and ends where the pointer is.
fn expect_free_preview(w: &Window, pointer: (f64, f64), what: &str) {
    let preview = w.state().drag_preview().expect("a drag in progress");
    assert!(preview.marks.is_empty(), "{what}: no line is drawn: {:?}", preview.marks);
    let (_, end) = preview.corners.expect("the drag's corners");
    assert!(near(end.0, pointer.0) && near(end.1, pointer.1), "{what}: the preview ends where the pointer is: {end:?} against {pointer:?}");
}

#[test]
fn a_drawn_corner_and_a_level_line_stay_free_of_the_dynamic_grid_and_no_line_shows() {
    let mut w = window();
    run_command(&mut w, "tool.rectangle", json!({}));
    for level in LEVELS {
        for pixels in OFFSETS {
            let pointer = (6.5, level - pixels / PPI);
            w.state_mut().select(&[]);
            w.rest();
            press_and_drag_to(&mut w, (5.5, 4.0), pointer);
            expect_free_preview(&w, pointer, &format!("rectangle {pixels} pixels below {level}"));
            let spot = at(&w, pointer.0, pointer.1);
            button(&mut w, spot, false);
            w.rest();
            let id = *shape_ids(&w).last().unwrap();
            let (x, y, width, height) = frame_of(&w, id);
            assert!(
                near(x, 5.5) && near(y, 4.0) && near(x + width, pointer.0) && near(y + height, pointer.1),
                "rectangle {pixels} pixels below {level}: the corner stays where the pointer was: {x}, {y}, {width}, {height}"
            );
            run_command(&mut w, "edit.undo", json!({}));
        }
    }
    run_command(&mut w, "tool.line", json!({}));
    for level in LEVELS {
        for side in [-1.0, 1.0] {
            let y = level + side * 5.0 / PPI;
            let (from, pointer) = ((4.5, y), (5.5, y));
            w.state_mut().select(&[]);
            w.rest();
            press_and_drag_to(&mut w, from, pointer);
            expect_free_preview(&w, pointer, &format!("level line 5 pixels off {level}"));
            let spot = at(&w, pointer.0, pointer.1);
            button(&mut w, spot, false);
            w.rest();
            let id = *shape_ids(&w).last().unwrap();
            let (x, y, width, _) = frame_of(&w, id);
            assert!(
                near(x, 4.5) && near(y, pointer.1) && near(x + width, 5.5),
                "level line 5 pixels off {level}: the end stays where the pointer was: {x}, {y}, {width}"
            );
            run_command(&mut w, "edit.undo", json!({}));
        }
    }
}

#[test]
fn a_drawn_corner_meets_no_level_of_another_shape_whichever_box_is_ticked() {
    let mut w = window();
    run_command(&mut w, "tool.rectangle", json!({}));
    let choices: Vec<Option<&str>> = std::iter::once(None).chain(SNAP_BOXES.into_iter().map(Some)).collect();
    for alone in choices {
        snap_box_only(&mut w, alone);
        for level in LEVELS {
            let pointer = (6.5, level - 4.0 / PPI);
            w.state_mut().select(&[]);
            w.rest();
            press_and_drag_to(&mut w, (5.5, 4.0), pointer);
            expect_free_preview(&w, pointer, &format!("{alone:?} alone, 4 pixels below {level}"));
            let spot = at(&w, pointer.0, pointer.1);
            button(&mut w, spot, false);
            w.rest();
            let id = *shape_ids(&w).last().unwrap();
            let (x, y, width, height) = frame_of(&w, id);
            assert!(
                near(x, 5.5) && near(y, 4.0) && near(x + width, pointer.0) && near(y + height, pointer.1),
                "{alone:?} alone, 4 pixels below {level}: the corner stays where the pointer was: {x}, {y}, {width}, {height}"
            );
            run_command(&mut w, "edit.undo", json!({}));
        }
    }
}
