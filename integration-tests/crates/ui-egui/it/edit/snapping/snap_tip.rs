//! The tip by the pointer while a drag holds a point near something it snaps or glues to: its words, when it shows and goes, the person's ScreenTips, and that a move of the pointer
//! that keeps the words lays the text out once.

use std::sync::Arc;

use diacraft_engine::snap::OPTIONS;
use egui::{Galley, Key, Pos2, Shape, vec2};
use serde_json::{Map, Value, json};

use crate::edit::guides::guides::{add_guide, page_id};
use crate::edit::text::editing::{at, edit_window, key};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, button, move_to, run_command};

/// The words of the tip as the window state tells them; `null` with no tip.
fn tip(w: &Window) -> Value {
    w.state().window_state()["snapTip"].clone()
}

/// The text shapes of the last frame that say `words`: the layout each was painted from.
fn painted(w: &Window, words: &str) -> Vec<Arc<Galley>> {
    fn walk(shape: &Shape, words: &str, into: &mut Vec<Arc<Galley>>) {
        match shape {
            Shape::Text(text) if text.galley.text() == words => into.push(Arc::clone(&text.galley)),
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, words, into)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, words, &mut found));
    found
}

/// The tip says `words` and it is on the screen once; with `None` there is no tip.
#[track_caller]
fn expect_tip(w: &Window, words: Option<&str>) {
    assert_eq!(tip(w), words.map_or(Value::Null, |words| json!(words)));
    if let Some(words) = words {
        assert_eq!(painted(w, words).len(), 1, "{words} is painted once");
    }
}

/// Every option off but Snap, Glue and `on`.
fn only(w: &mut Window, on: &[&str]) {
    let options: Map<String, Value> =
        OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "glue") || on.contains(&o.name)))).collect();
    run_command(w, "snap.set", Value::Object(options));
}

/// A window with a rectangle from (3, 3) to (5, 4).
fn rectangle() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [(3.0, 3.0), (5.0, 4.0)]}));
    w
}

/// A window with the Rectangle of the stencil dropped with its middle at (4, 3.5), which has a connection point in the middle of each side, and that of its right side.
fn dropped() -> (Window, (f64, f64)) {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 4.0, "y": 3.5}));
    run_command(&mut w, "snap.set", json!({"snap": true}));
    let width = diacraft_engine::stencil::find_master("rectangle").unwrap().width;
    (w, (4.0 + width / 2.0, 3.5))
}

/// Presses the Line tool on bare page far from the rectangle, and leaves the button down.
fn press_line(w: &mut Window) {
    key(w, Key::Num6, ctrl());
    let from = at(w, 9.1, 1.1);
    move_to(w, from);
    w.rest();
    button(w, from, true);
}

/// Moves the pointer, button down, to the page place (x, y) off by `off` screen points.
fn hold_at(w: &mut Window, x: f64, y: f64, off: (f32, f32)) -> Pos2 {
    let spot = at(w, x, y) + vec2(off.0, off.1);
    move_to(w, spot);
    w.step();
    spot
}

#[test]
fn a_line_end_near_a_vertex_says_snap_to_vertex_and_the_tip_goes_when_the_snap_ends() {
    let mut w = rectangle();
    only(&mut w, &["snap_vertices"]);
    expect_tip(&w, None);
    press_line(&mut w);
    // The first frame of the hit has the tip.
    hold_at(&mut w, 5.0, 3.0, (5.0, 4.0));
    expect_tip(&w, Some("Snap to Vertex"));
    let spot = hold_at(&mut w, 7.0, 2.0, (0.0, 0.0));
    expect_tip(&w, None);
    assert!(painted(&w, "Snap to Vertex").is_empty());
    button(&mut w, spot, false);
    w.rest();
    expect_tip(&w, None);
    run_command(&mut w, "edit.undo", json!({}));
    // Held on the vertex and let go, the tip goes with the drag.
    press_line(&mut w);
    let spot = hold_at(&mut w, 5.0, 3.0, (5.0, 4.0));
    button(&mut w, spot, false);
    w.rest();
    expect_tip(&w, None);
}

/// Each kind of place a point only takes has its "Snap" word; the grid, the ruler and a handle that an end would be left free at have none. A line's end
/// takes no line of another shape's alignment box.
#[test]
fn each_kind_of_snap_has_its_word() {
    let mut w = rectangle();
    for (option, (x, y), off, words) in [
        ("snap_vertices", (5.0, 3.0), (5.0, 4.0), Some("Snap to Vertex")),
        ("snap_handles", (5.0, 3.5), (5.0, 4.0), None),
        ("snap_handles", (5.0, 3.0), (5.0, 4.0), None),
        ("snap_geometry", (5.0, 3.2), (5.0, 0.0), Some("Snap to Geometry")),
        ("alignment_box", (4.0, 5.6), (6.0, 0.0), None),
        ("grid", (5.0, 6.0), (3.0, 3.0), None),
        ("ruler", (5.0, 6.0), (2.0, 2.0), None),
    ] {
        only(&mut w, &[option]);
        press_line(&mut w);
        let spot = hold_at(&mut w, x, y, off);
        assert!(w.state().window_state()["drawing"].is_object(), "{option}: the line is being drawn");
        expect_tip(&w, words);
        button(&mut w, spot, false);
        w.rest();
        run_command(&mut w, "edit.undo", json!({}));
    }
}

/// As it was seen: a rectangle dragged onto another says "Snap to Alignment Box".
#[test]
fn a_moved_shape_lined_up_with_another_says_snap_to_alignment_box() {
    let mut w = rectangle();
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [(7.0, 6.0), (8.0, 7.0)]}));
    only(&mut w, &["alignment_box"]);
    // Away from the pin, in the middle of the box.
    let from = at(&w, 7.5, 6.7);
    move_to(&mut w, from);
    w.rest();
    button(&mut w, from, true);
    // Its left side comes 0.05 inch short of the left side of the first.
    let spot = hold_at(&mut w, 3.55, 6.7, (0.0, 0.0));
    expect_tip(&w, Some("Snap to Alignment Box"));
    button(&mut w, spot, false);
    w.rest();
    expect_tip(&w, None);
}

/// The Connector tool and a dragged line end say "Glue to Connection Point" on a connection point, and nothing once the end is free again.
#[test]
fn an_end_that_would_glue_to_a_connection_point_says_so() {
    let (mut w, (x, y)) = dropped();
    run_command(&mut w, "tool.connector", json!({}));
    let from = at(&w, 9.0, 1.0);
    move_to(&mut w, from);
    w.rest();
    button(&mut w, from, true);
    hold_at(&mut w, x, y, (4.0, 3.0));
    expect_tip(&w, Some("Glue to Connection Point"));
    let spot = hold_at(&mut w, 7.0, 1.5, (0.0, 0.0));
    expect_tip(&w, None);
    button(&mut w, spot, false);
    w.rest();
    // Its free end dragged back onto the rectangle's connection point.
    run_command(&mut w, "tool.pointer", json!({}));
    let id = *crate::edit::text::editing::shape_ids(&w).last().unwrap();
    let end = w.state().connector_end_point(id, true).unwrap();
    move_to(&mut w, end);
    w.rest();
    button(&mut w, end, true);
    hold_at(&mut w, x, y, (-4.0, -3.0));
    expect_tip(&w, Some("Glue to Connection Point"));
}

/// A connector dragged onto the middle of another connector's path glues to a place on it, which no word was read for: the twin of "Snap to Geometry".
#[test]
fn an_end_that_would_glue_to_a_place_on_a_line_says_glue_to_geometry() {
    let mut w = edit_window([1280.0, 900.0]);
    // Its long leg runs 0.1875 in below its ends.
    run_command(&mut w, "connector.add", json!({"page": 1, "from": {"x": 3.0, "y": 3.1875}, "to": {"x": 6.0, "y": 3.1875}}));
    run_command(&mut w, "tool.connector", json!({}));
    let from = at(&w, 9.0, 1.0);
    move_to(&mut w, from);
    w.rest();
    button(&mut w, from, true);
    hold_at(&mut w, 4.3, 3.0, (0.0, 2.0));
    expect_tip(&w, Some("Glue to Geometry"));
}

/// A shape moved to a guide is held to it when it is let go, so the tip says "Glue"; with glue to guides off nothing is glued and the list has no "Snap" word for a guide.
#[test]
fn a_moved_shape_that_a_guide_would_hold_says_glue_to_guide() {
    let mut w = rectangle();
    only(&mut w, &["guides", "glue_guides"]);
    add_guide(&mut w, "vertical", 7.0);
    let id = crate::edit::text::editing::shape_ids(&w)[0];
    for (glue, words) in [(true, Some("Glue to Guide")), (false, None)] {
        run_command(&mut w, "snap.set", json!({"glue_guides": glue}));
        // Away from the pin, in the middle of the box.
        let from = at(&w, 3.5, 3.7);
        move_to(&mut w, from);
        w.rest();
        button(&mut w, from, true);
        // The right side of the rectangle comes 0.04 inch short of the guide.
        let spot = hold_at(&mut w, 5.46, 3.7, (0.0, 0.0));
        assert_eq!(w.state().selection(), [id]);
        expect_tip(&w, words);
        button(&mut w, spot, false);
        w.rest();
        run_command(&mut w, "edit.undo", json!({}));
    }
}

/// The end of a drawn line that a guide would hold says so, at a level or an upright guide and at one that is neither; with glue to guides off it says nothing.
#[test]
fn the_end_of_a_line_that_a_guide_would_hold_says_glue_to_guide() {
    for angle in [90.0, 60.0] {
        for (glue, words) in [(true, Some("Glue to Guide")), (false, None)] {
            let mut w = edit_window([1280.0, 900.0]);
            only(&mut w, &["guides", "glue_guides"]);
            let (page, guide) = (page_id(&w), add_guide(&mut w, "vertical", 6.0));
            run_command(&mut w, "guide.move", json!({"page": page, "id": guide, "pin": {"y": 4.0}}));
            run_command(&mut w, "guide.move", json!({"page": page, "id": guide, "angle": angle}));
            run_command(&mut w, "snap.set", json!({"glue_guides": glue}));
            press_line(&mut w);
            hold_at(&mut w, 6.03, 4.0, (0.0, 0.0));
            assert_eq!(tip(&w), words.map_or(Value::Null, |words| json!(words)), "at {angle} degrees");
        }
    }
}

/// So does the end of a line at a guide point. The end of a connector, which the point does not hold, says nothing there.
#[test]
fn the_end_of_a_line_that_a_guide_point_would_hold_says_glue_to_guide() {
    for (tool, glue, words) in [("line", true, Some("Glue to Guide")), ("line", false, None), ("connector", true, None)] {
        let mut w = edit_window([1280.0, 900.0]);
        only(&mut w, &["guides", "glue_guides"]);
        let page = page_id(&w);
        run_command(&mut w, "guide.add", json!({"page": page, "x": 6.0, "y": 4.0}));
        run_command(&mut w, "snap.set", json!({"glue_guides": glue}));
        run_command(&mut w, &format!("tool.{tool}"), json!({}));
        let from = at(&w, 9.1, 1.1);
        move_to(&mut w, from);
        w.rest();
        button(&mut w, from, true);
        hold_at(&mut w, 6.03, 4.02, (0.0, 0.0));
        expect_tip(&w, words);
    }
}

/// With Glue cleared the end on a connection point has no tip, since "Snap to Connection Point" is in no line of the table, and a corner taken by the Line tool with
/// Shape vertices under Snap to and not under Glue to says "Snap to Vertex".
#[test]
fn with_glue_cleared_the_tip_says_what_letting_go_does() {
    let (mut w, (x, y)) = dropped();
    run_command(&mut w, "snap.set", json!({"glue": false, "grid": false, "ruler": false}));
    run_command(&mut w, "tool.connector", json!({}));
    let from = at(&w, 9.0, 1.0);
    move_to(&mut w, from);
    w.rest();
    button(&mut w, from, true);
    let spot = hold_at(&mut w, x, y, (4.0, 3.0));
    expect_tip(&w, None);
    button(&mut w, spot, false);
    w.rest();
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_vertices": false, "snap_vertices": true}));
    press_line(&mut w);
    // Its lower right corner.
    hold_at(&mut w, x, 3.0, (5.0, 4.0));
    expect_tip(&w, Some("Snap to Vertex"));
}

/// A shape that is lined up by the dynamic grid alone has no tip: it is none of the words.
#[test]
fn a_move_lined_up_by_the_dynamic_grid_has_no_tip() {
    let mut w = rectangle();
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false}));
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [(6.0, 1.0), (8.0, 2.0)]}));
    let from = at(&w, 6.5, 1.7);
    move_to(&mut w, from);
    w.rest();
    button(&mut w, from, true);
    // Its top comes near the level of the other rectangle's top.
    hold_at(&mut w, 6.5, 3.72, (0.0, 0.0));
    assert!(!w.state().drag_preview().unwrap().marks.is_empty(), "the dynamic grid lines up");
    expect_tip(&w, None);
}

/// A stencil's tile dragged onto a guide says what the drop would glue to.
#[test]
fn a_dropped_master_that_a_guide_would_hold_says_glue_to_guide() {
    let mut w = edit_window([1280.0, 900.0]);
    only(&mut w, &["guides", "glue_guides"]);
    let page = page_id(&w);
    run_command(&mut w, "guide.add", json!({"page": page, "x": 6.0, "y": 4.0}));
    let tile = w.state().element("shapes.tile.Rectangle").expect("the tile is drawn").rect.center();
    let to = at(&w, 6.03, 4.03);
    move_to(&mut w, tile);
    button(&mut w, tile, true);
    for step in 1..=5 {
        move_to(&mut w, tile + (to - tile) * (step as f32 / 5.0));
    }
    assert_eq!(painted(&w, "Glue to Guide").len(), 1);
}

/// The tip follows Show other ScreenTips, which the tips of the drawing are under.
#[test]
fn the_tip_does_not_show_with_show_other_screentips_off() {
    let mut w = rectangle();
    only(&mut w, &["snap_vertices"]);
    run_command(&mut w, "window.otherTips", json!({"shown": false}));
    press_line(&mut w);
    hold_at(&mut w, 5.0, 3.0, (5.0, 4.0));
    expect_tip(&w, None);
    assert!(painted(&w, "Snap to Vertex").is_empty());
}

/// The text is laid out once for as long as the words stay the same: two frames with the pointer at another place paint the same layout.
#[test]
fn the_text_is_laid_out_once_while_the_words_stay() {
    let mut w = rectangle();
    only(&mut w, &["snap_vertices"]);
    press_line(&mut w);
    hold_at(&mut w, 5.0, 3.0, (5.0, 4.0));
    let first = painted(&w, "Snap to Vertex");
    hold_at(&mut w, 5.0, 3.0, (-4.0, 3.0));
    w.step();
    let next = painted(&w, "Snap to Vertex");
    assert_eq!((first.len(), next.len()), (1, 1));
    assert!(Arc::ptr_eq(&first[0], &next[0]), "one layout for the words");
}
