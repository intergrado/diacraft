//! Each box of Size & Position shows a length in the unit of its cell and reads a number with no unit in it (`docs/commands/shapes.md`; the vector). What is typed
//! gives the cell its unit. The status bar has the page's.

use serde_json::{Value, json};

use crate::edit::draw::lock_ghost::{drop_at, execute, select};
use crate::edit::text::editing::{edit_window, frame_of, shape_ids};
use crate::panes::panes::{open, shown_in, type_in, undo};
use crate::support::{Window, in_region, run_command};

const WIDTH: &str = "pane.size.width";
const HEIGHT: &str = "pane.size.height";
const X: &str = "pane.size.x";
const Y: &str = "pane.size.y";

/// A window on a page in `units` with a rectangle 2 by 1 inches at (4, 5), selected, and the pane open.
fn window_in(units: &str) -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.units", json!({"page": 1, "units": units}));
    let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
    execute(&mut w, "shape.size", json!({"ids": [id], "width": 2.0, "height": 1.0, "page": 1}));
    select(&mut w, &[id]);
    open(&mut w, "size_position");
    (w, id)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-4
}

fn width_of(w: &Window, id: u32) -> f64 {
    frame_of(w, id).2
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

/// The vector: the typed unit stays, through another selection, a drag and a command that names none, and the status bar says the page's.
#[test]
fn a_box_keeps_the_unit_that_was_typed_in_it() {
    let (mut w, id) = window_in("IN");
    let other = drop_at(&mut w, "rectangle", (7.0, 3.0));
    select(&mut w, &[id]);
    assert_eq!((shown_in(&w, WIDTH).as_str(), shown_in(&w, HEIGHT).as_str()), ("2 in", "1 in"));
    type_in(&mut w, WIDTH, "2.54 cm");
    assert_eq!((shown_in(&w, WIDTH).as_str(), shown_in(&w, HEIGHT).as_str()), ("2.54 cm", "1 in"));
    assert!(near(width_of(&w, id), 1.0));
    assert_eq!(w.state().selection_summary().as_deref(), Some("Width: 1 in   Height: 1 in   Angle: 0 deg"));
    select(&mut w, &[other]);
    assert!(shown_in(&w, WIDTH).ends_with(" in"));
    select(&mut w, &[id]);
    assert_eq!(shown_in(&w, WIDTH), "2.54 cm");
    for (typed, inches, shown) in [
        ("2.5 in + 1 cm", 2.5 + 1.0 / 2.54, "2.8937 in"),
        ("1 cm + 2.5 in", 2.5 + 1.0 / 2.54, "7.35 cm"),
        ("3", 3.0 / 2.54, "3 cm"),
        ("=MAX(1,2)", 2.0 / 2.54, "2 cm"),
        ("1 ft 2.5 in", 14.5, "1 ft. 2.5 in."),
        ("0.5 ft", 6.0, "0.5 ft"),
        ("=MAX(1 in, 2 cm)", 1.0, "1 in"),
        ("1 in", 1.0, "1 in"),
        ("2.54 cm", 1.0, "2.54 cm"),
    ] {
        type_in(&mut w, WIDTH, typed);
        assert_eq!(shown_in(&w, WIDTH), shown, "{typed}");
        assert!(near(width_of(&w, id), inches), "{typed}: {}", width_of(&w, id));
    }
    let frame = frame_of(&w, id);
    execute(&mut w, "shape.resize", json!({"id": id, "page": 1, "x": frame.0, "y": frame.1, "width": 2.0, "height": 1.0}));
    assert_eq!(shown_in(&w, WIDTH), "5.08 cm", "a handle changes the number and not the unit");
    undo(&mut w);
    undo(&mut w);
    assert_eq!(shown_in(&w, WIDTH), "1 in", "the unit alone was a step");
}

/// The text of the box typed again is no change, and the place has units of its own for X and for Y.
#[test]
fn each_box_has_the_unit_of_its_own_cell() {
    let (mut w, id) = window_in("IN");
    type_in(&mut w, X, "10.16 cm");
    assert_eq!((shown_in(&w, X).as_str(), shown_in(&w, Y).as_str()), ("10.16 cm", "5 in"));
    let before = revision(&w);
    type_in(&mut w, X, "10.16 cm");
    assert_eq!(revision(&w), before);
    type_in(&mut w, X, "12.7");
    assert_eq!(shown_in(&w, X), "12.7 cm");
    assert!(near(frame_of(&w, id).0 + 1.0, 5.0), "{:?}", frame_of(&w, id));
}

/// What DiaCraft draws and drops on a page in millimetres shows in them, and an inch typed there stays one.
#[test]
fn a_page_in_millimetres_shows_them_until_another_unit_is_typed() {
    let (mut w, id) = window_in("MM");
    assert_eq!([X, Y, WIDTH, HEIGHT].map(|name| shown_in(&w, name)), ["101.6 mm", "127 mm", "50.8 mm", "25.4 mm"]);
    execute(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]}));
    let drawn = *shape_ids(&w).last().unwrap();
    select(&mut w, &[drawn]);
    assert_eq!([X, Y, WIDTH, HEIGHT].map(|name| shown_in(&w, name)), ["50.8 mm", "38.1 mm", "50.8 mm", "25.4 mm"]);
    select(&mut w, &[id]);
    type_in(&mut w, WIDTH, "3 in");
    assert_eq!((shown_in(&w, WIDTH).as_str(), shown_in(&w, HEIGHT).as_str()), ("3 in", "25.4 mm"));
    type_in(&mut w, WIDTH, "2");
    assert_eq!((shown_in(&w, WIDTH).as_str(), near(width_of(&w, id), 2.0)), ("2 in", true));
}

/// The boxes of several shapes have the unit of the first chosen. A unit that is typed goes to each, and a number without one leaves each its own.
#[test]
fn several_shapes_show_the_first_chosen_units_and_take_the_unit_that_is_typed() {
    let (mut w, first) = window_in("IN");
    let second = drop_at(&mut w, "rectangle", (7.0, 5.0));
    execute(&mut w, "shape.size", json!({"ids": [second], "width": 2.0, "height": 1.0, "unit": "CM", "page": 1}));
    select(&mut w, &[first, second]);
    assert_eq!(shown_in(&w, WIDTH), "2 in");
    select(&mut w, &[second, first]);
    assert_eq!(shown_in(&w, WIDTH), "5.08 cm");
    select(&mut w, &[first, second]);
    type_in(&mut w, WIDTH, "2.54");
    assert!(near(width_of(&w, first), 2.54) && near(width_of(&w, second), 2.54));
    select(&mut w, &[first]);
    assert_eq!(shown_in(&w, WIDTH), "2.54 in", "it keeps its own");
    select(&mut w, &[second]);
    assert_eq!(shown_in(&w, WIDTH), "6.4516 cm", "it keeps its own");
    select(&mut w, &[first, second]);
    type_in(&mut w, WIDTH, "20 mm");
    for id in [first, second] {
        select(&mut w, &[id]);
        assert_eq!(shown_in(&w, WIDTH), "20 mm");
    }
}

#[test]
fn the_boxes_of_a_line_and_of_a_guide_keep_their_units() {
    let (mut w, _) = window_in("IN");
    execute(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 2.0], [3.0, 2.0]]}));
    let line = *shape_ids(&w).last().unwrap();
    select(&mut w, &[line]);
    type_in(&mut w, "pane.size.end_x", "10.16 cm");
    type_in(&mut w, "pane.size.length", "50.8 mm");
    let shown = |w: &Window| ["pane.size.begin_x", "pane.size.end_x", "pane.size.end_y", "pane.size.length"].map(|name| shown_in(w, name));
    assert_eq!(shown(&w), ["1 in", "7.62 cm", "2 in", "50.8 mm"]);
    execute(&mut w, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0}));
    run_command(&mut w, "edit.selectByType", json!({"types": ["guide"]}));
    type_in(&mut w, X, "5.08 cm");
    assert_eq!((shown_in(&w, X).as_str(), shown_in(&w, Y).ends_with(" in")), ("5.08 cm", true));
}

#[test]
fn the_weight_and_the_rounding_of_a_line_keep_their_units() {
    let (mut w, id) = window_in("IN");
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": false}));
    open(&mut w, "format_shape");
    for (name, typed, shown) in [
        ("pane.format.line.weight", "2", "2 pt"),
        ("pane.format.line.weight", "1 mm", "1 mm"),
        ("pane.format.line.weight", "2", "2 mm"),
        ("pane.format.line.weight", "0.75 pt", "0.75 pt"),
        ("pane.format.line.rounding", "0.25", "0.25 in"),
        ("pane.format.line.rounding", "5 mm", "5 mm"),
        ("pane.format.line.rounding", "10", "10 mm"),
        ("pane.format.line.rounding", "0.5 in", "0.5 in"),
    ] {
        type_in(&mut w, name, typed);
        assert_eq!(shown_in(&w, name), shown, "{name}: {typed}");
    }
    let look = execute(&mut w, "shape.formatting", json!({"ids": [id], "page": 1}))["shapes"][0].clone();
    assert_eq!((look["weight"].as_f64(), look["rounding"].as_f64()), (Some(0.75), Some(0.5)));
}

/// The decimal mark is the region's in every unit, and a program reads the point.
#[test]
fn a_typed_unit_has_the_decimal_mark_of_the_region() {
    let mut w = in_region("de-DE", || edit_window([1280.0, 900.0]));
    run_command(&mut w, "page.units", json!({"page": 1, "units": "IN"}));
    let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
    select(&mut w, &[id]);
    open(&mut w, "size_position");
    for (typed, shown) in [("1 ft 2,5 in", "1 ft. 2,5 in."), ("0,5 ft", "0,5 ft"), ("2,5 in + 1 in", "3,5 in"), ("=MAX(1;2) * 1,27 cm", "2,54 cm")] {
        type_in(&mut w, WIDTH, typed);
        assert_eq!(shown_in(&w, WIDTH), shown, "{typed}");
    }
    let units: Value = execute(&mut w, "shape.placement", json!({"ids": [id], "page": 1}))["shapes"][0]["units"].clone();
    assert_eq!(units["width"], "CM");
}
