//! The keys that scroll: the arrows with nothing selected, and Page Up, Page Down, Home and End, which move the view with something selected
//! too. With shapes selected the arrows move the shapes.

use egui::{Key, Modifiers};
use serde_json::json;

use super::scroll_bars::{letter, near, rect, seen};
use crate::edit::guides::guides::{add_guide, guides};
use crate::edit::text::editing::{click_at, key, legacy_drop};
use crate::support::{Rest, Window, run_command};

fn press_key(w: &mut Window, pressed: Key) {
    key(w, pressed, Modifiers::NONE);
}

fn shape(w: &Window) -> (f64, f64) {
    let shape = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap();
    let cell = |name: &str| shape.sheet.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap();
    (cell("PinX"), cell("PinY"))
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn drop_one(w: &mut Window) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn the_arrows_scroll_by_64_points_with_nothing_selected() {
    let mut w = letter();
    drop_one(&mut w);
    w.state_mut().select(&[]);
    let (was, at, steps) = (seen(&w), shape(&w), undo_len(&w));
    let inches = 64.0 / 96.0;
    press_key(&mut w, Key::ArrowRight);
    near(seen(&w).left, was.left + inches, "right");
    press_key(&mut w, Key::ArrowDown);
    near(seen(&w).top, was.top - inches, "down");
    press_key(&mut w, Key::ArrowLeft);
    press_key(&mut w, Key::ArrowUp);
    near(seen(&w).left, was.left, "back");
    near(seen(&w).top, was.top, "back");
    assert_eq!((shape(&w), undo_len(&w)), (at, steps), "nothing moved and nothing to undo");
}

/// With nothing selected, Shift with an arrow scrolls by 64 points as the arrow alone does.
#[test]
fn shift_with_an_arrow_and_nothing_selected_scrolls_by_64_points() {
    let mut w = letter();
    let (was, steps) = (seen(&w), undo_len(&w));
    let inches = 64.0 / 96.0;
    for (pressed, right, up) in [(Key::ArrowRight, 1.0, 0.0), (Key::ArrowDown, 0.0, -1.0), (Key::ArrowLeft, -1.0, 0.0), (Key::ArrowUp, 0.0, 1.0)] {
        let before = seen(&w);
        key(&mut w, pressed, Modifiers::SHIFT);
        near(seen(&w).left, before.left + right * inches, &format!("{pressed:?}, across"));
        near(seen(&w).top, before.top + up * inches, &format!("{pressed:?}, up"));
    }
    near(seen(&w).left, was.left, "back where it was");
    assert_eq!(undo_len(&w), steps);
}

/// With nothing selected, Alt or Ctrl with an arrow or Page Down does nothing.
#[test]
fn alt_and_ctrl_with_an_arrow_scroll_nothing() {
    let mut w = letter();
    let (was, steps) = (seen(&w), undo_len(&w));
    for (pressed, modifiers) in
        [(Key::ArrowRight, Modifiers::ALT), (Key::ArrowLeft, Modifiers::CTRL), (Key::ArrowDown, Modifiers::ALT), (Key::PageDown, Modifiers::ALT)]
    {
        key(&mut w, pressed, modifiers);
        near(seen(&w).left, was.left, "not across");
        near(seen(&w).top, was.top, "nor down");
    }
    assert_eq!(undo_len(&w), steps);
}

#[test]
fn page_up_and_page_down_scroll_by_three_quarters_of_a_view() {
    let mut w = letter();
    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    let was = seen(&w);
    let height = was.top - was.bottom;
    press_key(&mut w, Key::PageDown);
    near(seen(&w).top, was.top - 0.75 * height, "three quarters of a view down");
    press_key(&mut w, Key::PageUp);
    near(seen(&w).top, was.top, "and up");
}

/// Home puts the page's upper left corner in the upper left of the view. End goes down only: the lower left corner comes to the lower left. Each leaves half the room that a fit leaves above and below (27 points).
#[test]
fn home_and_end_put_the_left_corners_of_the_page_in_the_corners() {
    let mut w = letter();
    let margin = 27.0 / 96.0;
    press_key(&mut w, Key::Home);
    near(seen(&w).left, -margin, "left of Home");
    near(seen(&w).top, 11.0 + margin, "top of Home");
    press_key(&mut w, Key::End);
    near(seen(&w).left, -margin, "left of End");
    near(seen(&w).bottom, -margin, "bottom of End");
}

#[test]
fn the_keys_go_no_farther_than_the_bars() {
    let mut w = letter();
    for _ in 0..40 {
        press_key(&mut w, Key::ArrowLeft);
    }
    near(seen(&w).left, -8.5, "the end of the range");
}

#[test]
fn with_a_shape_selected_the_arrows_move_the_shape_and_the_view_stays() {
    let mut w = letter();
    let id = drop_one(&mut w);
    w.state_mut().select(&[id]);
    w.step();
    let (was, at, area) = (seen(&w), shape(&w), rect(&w, "canvas"));
    press_key(&mut w, Key::ArrowRight);
    assert!(shape(&w).0 > at.0, "the shape moved: {:?} {at:?}", shape(&w));
    near(seen(&w).left, was.left, "the view stayed");
    assert_eq!(rect(&w, "canvas"), area);
}

/// A shape, two shapes, a connector and a guide, each in a window of its own, selected. → the window and what to check stays: the selection, the shapes' places and the guide's.
fn selections() -> Vec<(&'static str, Window)> {
    let mut all = Vec::new();
    let mut one = letter();
    let id = drop_one(&mut one);
    one.state_mut().select(&[id]);
    all.push(("one shape", one));
    let mut two = letter();
    let ids = [drop_one(&mut two), drop_one(&mut two)];
    two.state_mut().select(&ids);
    all.push(("two shapes", two));
    let mut joined = letter();
    let (a, b) = (legacy_drop(&mut joined, "rectangle", 2.0, 3.0), legacy_drop(&mut joined, "rectangle", 5.0, 6.0));
    let page = joined.state().session().document().unwrap().pages.get(0).unwrap().id;
    let ends = json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}, "page": page});
    let connector = u32::try_from(joined.state_mut().execute("connector.add", &ends).unwrap()["id"].as_u64().unwrap()).unwrap();
    joined.state_mut().select(&[connector]);
    all.push(("a connector", joined));
    let mut guide = letter();
    add_guide(&mut guide, "vertical", 4.0);
    click_at(&mut guide, 4.0, 6.5);
    assert!(guide.state().selected_guide_id().is_some());
    all.push(("a guide", guide));
    for (_, w) in &mut all {
        w.rest();
    }
    all
}

/// What stays when the view moves: the selection, the drawing's revision and the guides' places.
fn held(w: &Window) -> (serde_json::Value, u64, usize, Vec<f64>) {
    let at = guides(w).iter().map(|g| g.at).collect();
    (w.state().window_state()["selection"].clone(), w.state().session().revision(), undo_len(w), at)
}

/// With something selected Page Down and Page Up move the view by three quarters of its height, Home to the upper left of the page and End to its lower left,
/// and what is selected stays selected and where it is, with nothing to undo.
#[test]
fn page_down_page_up_home_and_end_move_the_view_with_something_selected() {
    let margin = 27.0 / 96.0;
    for (what, mut w) in selections() {
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        let before = held(&w);
        let (was, height) = (seen(&w), seen(&w).top - seen(&w).bottom);
        press_key(&mut w, Key::PageDown);
        near(seen(&w).top, was.top - 0.75 * height, &format!("{what}: Page Down"));
        press_key(&mut w, Key::PageUp);
        near(seen(&w).top, was.top, &format!("{what}: Page Up"));
        press_key(&mut w, Key::Home);
        near(seen(&w).left, -margin / 2.0, &format!("{what}: Home, left"));
        near(seen(&w).top, 11.0 + margin / 2.0, &format!("{what}: Home, top"));
        press_key(&mut w, Key::End);
        near(seen(&w).left, -margin / 2.0, &format!("{what}: End, left"));
        near(seen(&w).bottom, -margin / 2.0, &format!("{what}: End, bottom"));
        assert_eq!(held(&w), before, "{what}");
    }
}

/// With a selection Shift and an arrow go on moving what is selected, by a point of the screen, and the view stays.
#[test]
fn shift_with_an_arrow_and_a_selection_still_moves_it() {
    let mut w = letter();
    let id = drop_one(&mut w);
    w.state_mut().select(&[id]);
    w.step();
    let (at, was) = (shape(&w), seen(&w));
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    assert!((shape(&w).0 - at.0 - 1.0 / 96.0).abs() < 1e-4, "by a point: {:?} {at:?}", shape(&w));
    near(seen(&w).left, was.left, "the view stayed");
}

/// The keys belong to whoever has the keyboard: with a text open or the Shapes window focused they leave the view alone.
#[test]
fn in_an_open_text_and_in_the_shapes_window_the_page_keys_leave_the_view() {
    let mut text = letter();
    let id = drop_one(&mut text);
    text.state_mut().select(&[id]);
    key(&mut text, Key::F2, Modifiers::NONE);
    text.rest();
    assert_eq!(text.state().window_state()["editingText"], json!(true), "a text is open");
    let was = seen(&text);
    for pressed in [Key::PageDown, Key::PageUp, Key::Home, Key::End] {
        press_key(&mut text, pressed);
        near(seen(&text).top, was.top, &format!("a text is open: {pressed:?}"));
    }
    let mut shapes = letter();
    let id = drop_one(&mut shapes);
    shapes.state_mut().select(&[id]);
    key(&mut shapes, Key::F6, Modifiers::NONE);
    for _ in 0..3 {
        key(&mut shapes, Key::Tab, Modifiers::NONE);
    }
    assert!(!shapes.state().window_state()["shapesFocus"].is_null(), "the Shapes window has the keyboard");
    let was = seen(&shapes);
    for pressed in [Key::PageDown, Key::PageUp, Key::Home, Key::End] {
        press_key(&mut shapes, pressed);
        near(seen(&shapes).top, was.top, &format!("the Shapes window: {pressed:?}"));
    }
}
