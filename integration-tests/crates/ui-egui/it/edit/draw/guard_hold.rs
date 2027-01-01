//! In the window: a cell that a `GUARD` holds keeps its number, everything else of the drag, key, handle or typed value happens, and nothing is said. The
//! preview shows what the release will do. The window holds no rule of its own: it sends the act and shows the answer.

use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::draw::lock_ghost::{assert_ghost, drop_at, execute, ghosts, press_and_move, release, resize_to, screen_box, select, window};
use crate::edit::select_look::selection_look::handles;
use crate::edit::text::editing::{at, frame_of, key, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::shown_in;
use crate::support::{Rest, Window, click, run_command};

const TOL: f64 = 1.0e-3;

/// The boxes of the table: 1.5 by 1 inches, with the middle at `at`, holding `GUARD(formula)` in the cell `cell`, selected.
fn held_box(at: (f64, f64), cell: &str, formula: &str) -> (Window, u32) {
    let mut w = window();
    let id = boxed(&mut w, at);
    guard(&mut w, id, cell, formula);
    select(&mut w, &[id]);
    (w, id)
}

fn boxed(w: &mut Window, at: (f64, f64)) -> u32 {
    let id = drop_at(w, "rectangle", at);
    resize_to(w, id, 1.5, 1.0);
    id
}

fn guard(w: &mut Window, id: u32, cell: &str, formula: &str) {
    execute(w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": format!("GUARD({formula})")}));
}

fn pin_of(w: &Window, id: u32) -> (f64, f64) {
    let f = frame_of(w, id);
    (f.0 + f.2 / 2.0, f.1 + f.3 / 2.0)
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn said(w: &Window) -> String {
    w.state().notice().unwrap_or("").to_owned()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

/// Drags from the page place `from` by `by` and reads nothing: a whole drag, press to release.
fn drag(w: &mut Window, from: (f64, f64), by: (f64, f64)) {
    let (a, b) = (at(w, from.0, from.1), at(w, from.0 + by.0, from.1 + by.1));
    press_and_move(w, a, b);
    release(w, b);
}

/// Types `text` into the box `name` of the Size & Position window and sends it with Enter.
fn type_into(w: &mut Window, name: &str, text: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
    key(w, Key::A, ctrl());
    type_text(w, text);
    key(w, Key::Enter, Modifiers::NONE);
    w.rest();
}

/// The first row of the table: a shape whose `PinX` is held, dragged by 1 and 1, shows a dashed outline that goes only up, and stands there after the release.
#[test]
fn a_drag_shows_and_leaves_the_free_way_only() {
    let (mut w, id) = held_box((3.0, 6.0), "PinX", "3 in");
    let (before, was) = (steps(&w), said(&w));
    let (a, b) = (at(&w, 3.0, 6.0), at(&w, 4.0, 7.0));
    press_and_move(&mut w, a, b);
    assert_ghost("the preview", &ghosts(&w), screen_box(&w, id, (0.0, 1.0)));
    assert_eq!(ghosts(&w).len(), 1, "one outline");
    release(&mut w, b);
    let now = pin_of(&w, id);
    assert!(near(now.0, 3.0) && near(now.1, 7.0), "{now:?}");
    assert_eq!((steps(&w), said(&w)), (before + 1, was));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The fourth row: a selection of a held shape and a free one, dragged by 1 and 1. The free one goes all the way and the held one up only.
#[test]
fn a_selection_with_one_held_shape_moves_whole_but_for_the_held_cell() {
    let mut w = window();
    let held = boxed(&mut w, (3.0, 6.0));
    let free = boxed(&mut w, (6.0, 6.0));
    guard(&mut w, held, "PinX", "3 in");
    select(&mut w, &[held, free]);
    let (before, was) = (steps(&w), said(&w));
    let (a, b) = (at(&w, 6.0, 6.0), at(&w, 7.0, 7.0));
    press_and_move(&mut w, a, b);
    let shown = ghosts(&w);
    assert_ghost("the held one", &shown, screen_box(&w, held, (0.0, 1.0)));
    assert_ghost("the free one", &shown, screen_box(&w, free, (1.0, 1.0)));
    release(&mut w, b);
    let (one, two) = (pin_of(&w, held), pin_of(&w, free));
    assert!(near(one.0, 3.0) && near(one.1, 7.0) && near(two.0, 7.0) && near(two.1, 7.0), "{one:?} and {two:?}");
    assert_eq!((steps(&w), said(&w)), (before + 1, was));
}

/// The second row: the arrow keys do nothing along a held axis, with no undo step and no words, and nudge along the free one.
#[test]
fn the_arrow_keys_nudge_the_free_way_only_and_say_nothing() {
    let (mut w, id) = held_box((3.0, 6.0), "PinX", "3 in");
    let (before, was, quiet) = (steps(&w), pin_of(&w, id), said(&w));
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    assert_eq!((steps(&w), pin_of(&w, id)), (before, was), "left and right do nothing");
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    let now = pin_of(&w, id);
    assert!(near(now.0, 3.0) && now.1 > was.1, "up nudges: {now:?}, was {was:?}");
    assert_eq!((steps(&w), said(&w)), (before + 1, quiet));
}

/// The third row: a place typed for the held axis leaves the shape, the box shows the number it had, and nothing is said.
#[test]
fn a_place_typed_for_a_held_axis_comes_back_without_a_word() {
    let (mut w, id) = held_box((3.0, 6.0), "PinX", "3 in");
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    let (before, was, quiet) = (steps(&w), pin_of(&w, id), said(&w));
    type_into(&mut w, "pane.size.x", "6.5");
    assert_eq!((steps(&w), pin_of(&w, id), said(&w)), (before, was, quiet));
    assert_eq!(shown_in(&w, "pane.size.x"), "3 in");
    type_into(&mut w, "pane.size.y", "2");
    let now = pin_of(&w, id);
    assert!(near(now.0, 3.0) && near(now.1, 2.0), "the other axis is typed as usual: {now:?}");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The eighth row: a width typed for a held width comes back, and nothing is said.
#[test]
fn a_width_typed_for_a_held_width_comes_back_without_a_word() {
    let (mut w, id) = held_box((3.0, 3.0), "Width", "1.5 in");
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    let (before, was, quiet) = (steps(&w), frame_of(&w, id), said(&w));
    type_into(&mut w, "pane.size.width", "2.5");
    assert_eq!((steps(&w), frame_of(&w, id), said(&w)), (before, was, quiet));
    assert_eq!(shown_in(&w, "pane.size.width"), "1.5 in");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The sixth row: a corner handle of a shape with a held width sizes the height alone. The preview is what the release leaves, `PinX` stays and `PinY` goes up by half.
#[test]
fn a_corner_drag_of_a_shape_with_a_held_width_previews_the_height_alone() {
    let (mut w, id) = held_box((3.0, 3.0), "Width", "1.5 in");
    let (before, quiet) = (steps(&w), said(&w));
    let (a, b) = (at(&w, 3.75, 3.5), at(&w, 4.25, 4.0));
    press_and_move(&mut w, a, b);
    let shown = w.state().drag_preview().and_then(|d| d.sized).expect("a resize preview");
    release(&mut w, b);
    let now = frame_of(&w, id);
    assert!(near(now.2, 1.5) && near(now.3, 1.5), "{now:?}");
    let pin = pin_of(&w, id);
    assert!(near(pin.0, 3.0) && near(pin.1, 3.25), "{pin:?}");
    assert!(
        near(shown.0, now.0) && near(shown.1, now.1) && near(shown.2, now.2) && near(shown.3, now.3),
        "the preview {shown:?} is the release {now:?}"
    );
    assert_eq!((steps(&w), said(&w)), (before + 1, quiet));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The seventh row: a side handle that changes only the held width does nothing, and the eight handles look as they do on any shape.
#[test]
fn a_side_drag_along_a_held_width_does_nothing_and_the_handles_stay_as_they_were() {
    let (mut w, id) = held_box((3.0, 3.0), "Width", "1.5 in");
    let marks = handles(&w).len();
    let mut plain = window();
    let plain_id = boxed(&mut plain, (3.0, 3.0));
    select(&mut plain, &[plain_id]);
    assert_eq!(marks, handles(&plain).len(), "the handles of a held shape look as any others");
    let (before, was, quiet) = (steps(&w), frame_of(&w, id), said(&w));
    drag(&mut w, (3.75, 3.0), (0.5, 0.0));
    assert_eq!((steps(&w), frame_of(&w, id), said(&w)), (before, was, quiet));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The ninth row: the round handle of a shape whose angle is held turns nothing, and nothing is said.
#[test]
fn the_round_handle_of_a_held_angle_turns_nothing() {
    let (mut w, id) = held_box((6.0, 3.0), "Angle", "0 deg");
    let (before, was, quiet) = (steps(&w), frame_of(&w, id), said(&w));
    drag(&mut w, (6.0, 3.875), (1.0, -0.875));
    assert_eq!((steps(&w), frame_of(&w, id), said(&w)), (before, was, quiet));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The tenth row: Rotate Right 90 is there for a held angle, and changes nothing.
#[test]
fn rotate_right_of_a_held_angle_changes_nothing() {
    let (mut w, id) = held_box((6.0, 3.0), "Angle", "0 deg");
    let (before, was, quiet) = (steps(&w), frame_of(&w, id), said(&w));
    run_command(&mut w, "arrange.rotate", json!({"by": -90}));
    assert_eq!((steps(&w), frame_of(&w, id), said(&w)), (before, was, quiet));
    assert_eq!(w.state().ui_panics(), 0);
}
