//! The rulers' zero moved by hand: a drag with Ctrl held from a ruler or from the corner where
//! the rulers meet, and a double-click on the corner. The pointer and the keys are given to egui as a person's would be.

use egui::{CursorIcon, Key, Modifiers, Pos2};
use serde_json::json;

use crate::edit::guides::guides::{element_center, guides, near, page_id, press_and_drag, undo};
use crate::edit::text::editing::{at, edit_window, hold, key};
use crate::support::{Rest, Window, button, click, move_to, run_command};

/// The first page's ruler zeros and grid origins, `[zero x, origin x, zero y, origin y]`, paper inches.
fn zeros(w: &mut Window) -> [f64; 4] {
    let page = page_id(w);
    let read = w.state_mut().execute("page.ruler_grid_settings", &json!({"page": page})).unwrap();
    let of = |axis: &str, field: &str| read[axis][field].as_f64().unwrap();
    [of("x", "ruler_zero"), of("x", "grid_origin"), of("y", "ruler_zero"), of("y", "grid_origin")]
}

fn all_near(a: [f64; 4], b: [f64; 4], by: f64) -> bool {
    a.iter().zip(b).all(|(a, b)| near(*a, b, by))
}

/// A screen pixel or so, in paper inches.
fn pixel(w: &Window) -> f64 {
    1.5 / w.state().window_state()["pointsPerInch"].as_f64().unwrap()
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn points(w: &mut Window) -> usize {
    let page = page_id(w);
    w.state_mut().execute("guide.list", &json!({"page": page})).unwrap()["points"].as_array().unwrap().len()
}

/// The lines of the zero being dragged: (vertical, horizontal) are drawn.
fn lines(w: &Window) -> (bool, bool) {
    (w.state().element("canvas.zero_drag.vertical").is_some(), w.state().element("canvas.zero_drag.horizontal").is_some())
}

/// Presses at `from` with Ctrl held, drags to `to` and stops with the button still down.
fn ctrl_press_and_drag(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    hold(w, Modifiers::COMMAND);
    press_and_drag(w, from, to);
}

/// Lets the button go at `to`, and Ctrl after it.
fn release(w: &mut Window, to: Pos2) {
    button(w, to, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

fn ctrl_drag(w: &mut Window, from: Pos2, to: Pos2) {
    ctrl_press_and_drag(w, from, to);
    release(w, to);
}

/// Time passes, so that the next click is no part of the last double click.
fn pause(w: &mut Window) {
    for _ in 0..40 {
        w.step();
    }
}

fn double_click(w: &mut Window, at: Pos2) {
    pause(w);
    click(w, at);
    click(w, at);
    w.rest();
}

#[test]
fn a_ctrl_drag_from_the_corner_moves_both_zeros_and_a_double_click_puts_them_back() {
    // V2.
    let mut w = edit_window([1280.0, 900.0]);
    let (corner, to) = (element_center(&w, "canvas.ruler.corner"), at(&w, 3.0, 2.0));
    let (revision, before) = (w.state().session().revision(), steps(&w));
    ctrl_press_and_drag(&mut w, corner, to);
    // While it is dragged: two lines through the pointer, across the drawing area, and nothing written.
    let canvas = w.state().element("canvas").unwrap().rect;
    let upright = w.state().element("canvas.zero_drag.vertical").expect("an upright line").rect;
    let level = w.state().element("canvas.zero_drag.horizontal").expect("a level line").rect;
    assert!(near(f64::from(upright.center().x), f64::from(to.x), 1.0) && upright.height() >= canvas.height() - 1.0, "{upright:?}");
    assert!(near(f64::from(level.center().y), f64::from(to.y), 1.0) && level.width() >= canvas.width() - 1.0, "{level:?}");
    assert_eq!(w.state().session().revision(), revision, "nothing is sent while the button is down");
    release(&mut w, to);
    let (got, tol) = (zeros(&mut w), pixel(&w));
    assert!(all_near(got, [3.0, 3.0, 2.0, 2.0], tol), "both zeros and the grid with them: {got:?}");
    assert!(guides(&w).is_empty() && points(&mut w) == 0, "no guide");
    assert_eq!((next_undo(&w).as_deref(), steps(&w)), (Some("Move Ruler Zero"), before + 1));
    assert_eq!(lines(&w), (false, false), "nothing is left painted");
    double_click(&mut w, corner);
    assert!(all_near(zeros(&mut w), [0.0; 4], 1e-9), "{:?}", zeros(&mut w));
    assert_eq!((next_undo(&w).as_deref(), steps(&w)), (Some("Move Ruler Zero"), before + 2));
    let revision = w.state().session().revision();
    double_click(&mut w, corner);
    assert_eq!((w.state().session().revision(), steps(&w)), (revision, before + 2), "a page already there takes no step");
    assert!(guides(&w).is_empty() && points(&mut w) == 0, "the first press of a double click makes no guide point");
    undo(&mut w);
    assert!(all_near(zeros(&mut w), [3.0, 3.0, 2.0, 2.0], tol), "one Undo brings the zeros and the grid back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_top_ruler_moves_x_only_and_the_left_ruler_y_only_each_in_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let before = steps(&w);
    let (top, to) = (element_center(&w, "canvas.ruler.top"), at(&w, 3.0, 4.0));
    ctrl_press_and_drag(&mut w, top, to);
    assert_eq!(lines(&w), (true, false), "the top ruler moves the x zero, an upright line");
    release(&mut w, to);
    let tol = pixel(&w);
    assert!(all_near(zeros(&mut w), [3.0, 3.0, 0.0, 0.0], tol), "{:?}", zeros(&mut w));
    assert_eq!((next_undo(&w).as_deref(), steps(&w)), (Some("Move Ruler Zero"), before + 1));
    undo(&mut w);
    assert!(all_near(zeros(&mut w), [0.0; 4], 1e-9), "{:?}", zeros(&mut w));
    let (left, to) = (element_center(&w, "canvas.ruler.left"), at(&w, 5.0, 2.0));
    ctrl_press_and_drag(&mut w, left, to);
    assert_eq!(lines(&w), (false, true), "the left ruler moves the y zero, a level line");
    release(&mut w, to);
    assert!(all_near(zeros(&mut w), [0.0, 0.0, 2.0, 2.0], tol), "{:?}", zeros(&mut w));
    assert_eq!(steps(&w), before + 1);
    undo(&mut w);
    assert!(all_near(zeros(&mut w), [0.0; 4], 1e-9), "{:?}", zeros(&mut w));
    assert!(guides(&w).is_empty(), "no guide");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_zero_is_where_the_pointer_was_at_any_zoom_and_on_a_scaled_page() {
    for (percent, scaled) in [(50, false), (400, false), (100, true)] {
        let mut w = edit_window([1280.0, 900.0]);
        if scaled {
            run_command(&mut w, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 1, "drawing_unit": "ft"}));
        }
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        let corner = element_center(&w, "canvas.ruler.corner");
        let to = w.state().element("canvas").unwrap().rect.center() + egui::vec2(-90.0, 60.0);
        let want = w.state().page_point_at(to).unwrap();
        ctrl_drag(&mut w, corner, to);
        let (got, tol) = (zeros(&mut w), pixel(&w));
        assert!(all_near(got, [want.0, want.0, want.1, want.1], tol), "{percent}% scaled {scaled}: {got:?}, want {want:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn an_origin_typed_apart_stays_while_the_other_axis_follows() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.ruler_grid", json!({"grid_origin_x": 1.0}));
    let (corner, to) = (element_center(&w, "canvas.ruler.corner"), at(&w, 3.0, 2.0));
    ctrl_drag(&mut w, corner, to);
    let (got, tol) = (zeros(&mut w), pixel(&w));
    assert!(near(got[0], 3.0, tol) && near(got[1], 1.0, 1e-9), "x keeps the typed origin: {got:?}");
    assert!(near(got[2], 2.0, tol) && near(got[3], got[2], 1e-9), "y follows: {got:?}");
}

#[test]
fn ctrl_is_read_at_the_press_and_without_it_a_drag_makes_a_guide_as_before() {
    let mut w = edit_window([1280.0, 900.0]);
    // Ctrl pressed after the drag began: still a guide, and still a guide point.
    for (name, to) in [("canvas.ruler.top", (3.0, 4.0)), ("canvas.ruler.corner", (5.0, 2.0))] {
        let (from, to) = (element_center(&w, name), at(&w, to.0, to.1));
        press_and_drag(&mut w, from, to);
        hold(&mut w, Modifiers::COMMAND);
        move_to(&mut w, to);
        assert_eq!(lines(&w), (false, false), "{name}: no zero is dragged");
        release(&mut w, to);
    }
    assert_eq!((guides(&w).len(), points(&mut w)), (1, 1));
    assert!(all_near(zeros(&mut w), [0.0; 4], 1e-9), "{:?}", zeros(&mut w));
    // Ctrl let go after the press changes nothing: the zero is moved.
    let (corner, to) = (element_center(&w, "canvas.ruler.corner"), at(&w, 6.0, 3.0));
    ctrl_press_and_drag(&mut w, corner, to);
    hold(&mut w, Modifiers::NONE);
    move_to(&mut w, to);
    release(&mut w, to);
    let (got, tol) = (zeros(&mut w), pixel(&w));
    assert!(near(got[0], 6.0, tol) && near(got[2], 3.0, tol), "{got:?}");
    assert_eq!((guides(&w).len(), points(&mut w)), (1, 1), "and nothing else is made");
}

#[test]
fn a_zero_drag_let_go_outside_dropped_by_escape_or_left_by_another_page_writes_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    let first = page_id(&w);
    run_command(&mut w, "page.add", json!({}));
    let second = w.state().session().document().unwrap().pages.get(1).unwrap().id;
    run_command(&mut w, "page.select", json!({"id": first}));
    let (corner, inside) = (element_center(&w, "canvas.ruler.corner"), at(&w, 5.0, 4.0));
    let top = element_center(&w, "canvas.ruler.top");
    let (revision, before) = (w.state().session().revision(), steps(&w));
    // Let go over the rulers, and above the drawing area.
    for end in [corner, top, Pos2::new(5.0, 5.0)] {
        ctrl_press_and_drag(&mut w, corner, inside);
        move_to(&mut w, end);
        assert_eq!(lines(&w), (false, false), "{end:?}: no line over the rulers or outside");
        release(&mut w, end);
    }
    // Escape, with Ctrl still held.
    ctrl_press_and_drag(&mut w, corner, inside);
    key(&mut w, Key::Escape, Modifiers::COMMAND);
    assert_eq!(lines(&w), (false, false), "Escape takes the lines away");
    release(&mut w, inside);
    assert_eq!(w.state().session().revision(), revision, "nothing is written");
    // A program turns to another page during the drag.
    ctrl_press_and_drag(&mut w, corner, inside);
    run_command(&mut w, "page.select", json!({"id": second}));
    // Turning the page is a step of its own, and the only one.
    assert_eq!((steps(&w), next_undo(&w).as_deref()), (before + 1, Some("Go To Page")));
    move_to(&mut w, inside);
    assert_eq!(lines(&w), (false, false), "nothing is left painted");
    release(&mut w, inside);
    assert_eq!(steps(&w), before + 1, "the drag makes no step, and the last is {:?}", next_undo(&w));
    assert!(all_near(zeros(&mut w), [0.0; 4], 1e-9), "{:?}", zeros(&mut w));
    let other = w.state_mut().execute("page.ruler_grid_settings", &json!({"page": second})).unwrap();
    assert_eq!((other["x"]["ruler_zero"].as_f64(), other["y"]["ruler_zero"].as_f64()), (Some(0.0), Some(0.0)), "nor on the other page");
    assert!(guides(&w).is_empty() && points(&mut w) == 0);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_zero_drag_does_not_show_hidden_guides() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "view.guides", json!({"on": false}));
    let (corner, to) = (element_center(&w, "canvas.ruler.corner"), at(&w, 3.0, 2.0));
    ctrl_press_and_drag(&mut w, corner, to);
    assert_eq!(lines(&w), (true, true), "the lines show while the guides are hidden");
    release(&mut w, to);
    assert_eq!(w.state().window_state()["guides"], json!(false));
}

#[test]
fn a_ruler_with_ctrl_held_shows_a_cross() {
    let mut w = edit_window([1280.0, 900.0]);
    for (name, plain) in [("canvas.ruler.top", CursorIcon::ResizeVertical), ("canvas.ruler.left", CursorIcon::ResizeHorizontal)] {
        let from = element_center(&w, name);
        for _ in 0..3 {
            move_to(&mut w, from);
        }
        assert_eq!(w.output().platform_output.cursor_icon, plain, "{name}");
        hold(&mut w, Modifiers::COMMAND);
        move_to(&mut w, from);
        assert_eq!(w.output().platform_output.cursor_icon, CursorIcon::Crosshair, "{name} with Ctrl");
        hold(&mut w, Modifiers::NONE);
    }
}
