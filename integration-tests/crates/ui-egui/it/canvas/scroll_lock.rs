//! The arrow keys, Page Up and Page Down with Scroll Lock on: they scroll the drawing, and what is
//! selected stays. The state of the key comes from the program's side of the window, which these tests stand in for.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use diacraft_ui_egui::ScrollLock;
use diacraft_ui_egui::clock::Clock;
use diacraft_ui_egui::edit::plain_text;
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase};
use serde_json::{Value, json};

use super::scroll_bars::{near, seen};
use crate::edit::autoconnect::keyboard_presses::press_in_one_frame;
use crate::edit::guides::guides::{add_guide, guides};
use crate::edit::points::edit_points::{pencil_on_a_path, points, undo_steps};
use crate::edit::text::autocorrect::turn_off;
use crate::edit::text::editing::{click_at, edit_window_with, frame_of, key, legacy_drop, shape_ids, type_text};
use crate::panes::panes::open;
use crate::support::{Rest, Window, click, run_command};

/// How far one press of an arrow scrolls at 100%, in inches: as far as with nothing selected.
const STEP: f64 = 64.0 / 96.0;

/// Each arrow key with the way it scrolls: to the right and up, in inches.
const ARROWS: [(Key, f64, f64); 4] =
    [(Key::ArrowRight, STEP, 0.0), (Key::ArrowLeft, -STEP, 0.0), (Key::ArrowUp, 0.0, STEP), (Key::ArrowDown, 0.0, -STEP)];

/// A Scroll Lock whose state the test sets, and that counts how often it is asked. A clone is the same key.
#[derive(Clone, Default)]
struct Lock {
    on: Rc<Cell<Option<bool>>>,
    asked: Rc<Cell<usize>>,
}

impl Lock {
    fn set(&self, on: bool) {
        self.on.set(Some(on));
    }

    /// How often the window asked since this was last read.
    fn asked(&self) -> usize {
        self.asked.take()
    }
}

impl ScrollLock for Lock {
    fn is_on(&mut self) -> Option<bool> {
        self.asked.set(self.asked.get() + 1);
        self.on.get()
    }
}

/// A window at 100% on an empty landscape page, whose system says that Scroll Lock is `on` (`None`: it cannot tell).
fn window(on: Option<bool>) -> (Window, Lock) {
    let lock = Lock::default();
    lock.on.set(on);
    let host = Box::new(lock.clone());
    (edit_window_with([1280.0, 900.0], |app| app.with_scroll_lock(Some(host))), lock)
}

/// `count` rectangles drawn in a row and selected. → their ids.
fn selected(w: &mut Window, count: u32) -> Vec<u32> {
    let ids: Vec<u32> = (0..count)
        .map(|n| {
            let left = 3.0 + 1.5 * f64::from(n);
            run_command(w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[left, 4.0], [left + 1.0, 4.6]]}));
            *shape_ids(w).last().unwrap()
        })
        .collect();
    run_command(w, "edit.select", json!({"ids": ids}));
    ids
}

/// The upper left corner of what the drawing area shows, in inches.
fn corner(w: &Window) -> (f64, f64) {
    (seen(w).left, seen(w).top)
}

/// What the window says of the lock.
fn said(w: &Window) -> Value {
    w.state().window_state()["scrollLock"].clone()
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

/// Presses each arrow, alone and with Shift, and holds the view to where the key scrolls it: as far with Shift as without.
#[track_caller]
fn each_arrow_scrolls(w: &mut Window, what: &str) {
    let revision_before = revision(w);
    for held in [Modifiers::NONE, Modifiers::SHIFT] {
        for (pressed, right, up) in ARROWS {
            let (left, top) = corner(w);
            key(w, pressed, held);
            near(corner(w).0, left + right, &format!("{what}, {held:?} {pressed:?}, across"));
            near(corner(w).1, top + up, &format!("{what}, {held:?} {pressed:?}, up"));
        }
    }
    assert_eq!(revision(w), revision_before, "{what}: the drawing is as it was");
}

/// Presses Page Down and Page Up and holds the view to `share` of its height.
#[track_caller]
fn the_page_keys_scroll(w: &mut Window, share: f64, what: &str) {
    let (revision_before, (left, top)) = (revision(w), corner(w));
    let height = seen(w).top - seen(w).bottom;
    key(w, Key::PageDown, Modifiers::NONE);
    near(corner(w).1, top - share * height, &format!("{what}, down"));
    key(w, Key::PageUp, Modifiers::NONE);
    near(corner(w).1, top, &format!("{what}, and up"));
    near(corner(w).0, left, &format!("{what}, not across"));
    assert_eq!(revision(w), revision_before, "{what}: the drawing is as it was");
}

#[test]
fn with_the_lock_on_the_arrows_scroll_and_the_shapes_selected_stay() {
    for count in [1, 3] {
        let (mut w, lock) = window(Some(true));
        let ids = selected(&mut w, count);
        let (at, steps) = (ids.iter().map(|id| frame_of(&w, *id)).collect::<Vec<_>>(), undo_steps(&w));
        each_arrow_scrolls(&mut w, &format!("{count} shapes"));
        assert_eq!(ids.iter().map(|id| frame_of(&w, *id)).collect::<Vec<_>>(), at);
        assert_eq!(w.state().window_state()["selection"], json!(ids), "they stay selected");
        assert_eq!(undo_steps(&w), steps, "and there is nothing to undo");
        // Off again, the same keys move the shapes, and the view stays.
        lock.set(false);
        let was = corner(&w);
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
        for (id, at) in ids.iter().zip(&at) {
            assert!(frame_of(&w, *id).0 > at.0, "shape {id} moved to the right");
        }
        near(corner(&w).0, was.0, "the view stayed");
        assert_eq!(undo_steps(&w), steps + 1);
    }
}

#[test]
fn with_the_lock_on_a_guide_selected_stays() {
    let (mut w, lock) = window(Some(true));
    add_guide(&mut w, "vertical", 4.0);
    click_at(&mut w, 4.0, 6.5);
    assert!(w.state().selected_guide_id().is_some());
    each_arrow_scrolls(&mut w, "a guide");
    assert!((guides(&w)[0].at - 4.0).abs() < 1e-9, "{:?}", guides(&w));
    lock.set(false);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!((guides(&w)[0].at - 4.03125).abs() < 1e-6, "off: {:?}", guides(&w));
}

/// A shape and a guide selected together move together, and stay together.
#[test]
fn with_the_lock_on_a_shape_and_a_guide_selected_together_stay() {
    let (mut w, lock) = window(Some(true));
    let id = selected(&mut w, 1)[0];
    add_guide(&mut w, "vertical", 6.0);
    run_command(&mut w, "edit.selectByType", json!({"types": ["shape", "guide"]}));
    let at = frame_of(&w, id);
    each_arrow_scrolls(&mut w, "a shape and a guide");
    lock.set(false);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    let by = (frame_of(&w, id).0 - at.0, guides(&w)[0].at - 6.0);
    assert!((by.0 - 0.03125).abs() < 1e-6 && (by.1 - 0.03125).abs() < 1e-6, "off, both go one step: {by:?}");
}

/// In the window of a group the arrows scroll from the view that is fitted to the members, as they do there with nothing selected.
#[test]
fn with_the_lock_on_the_arrows_scroll_the_window_of_a_group() {
    let (mut w, lock) = window(Some(true));
    let ids = selected(&mut w, 2);
    let group = w.state_mut().execute("shape.group", &json!({"ids": ids, "page": 1})).unwrap()["id"].clone();
    run_command(&mut w, "window.openGroup", json!({"id": group, "page": 1}));
    run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
    let step = 64.0 / w.state().window_state()["pointsPerInch"].as_f64().unwrap();
    let ((left, top), before) = (corner(&w), revision(&w));
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    near(corner(&w).0, left + step, "to the right");
    near(corner(&w).1, top + step, "and up");
    assert_eq!((revision(&w), lock.asked()), (before, 2));
    assert_eq!(w.state().window_state()["selection"], json!([ids[0]]), "the member stays selected");
}

/// The vertex that the Pencil has selected is selected as a shape is: with the lock on it stays too.
#[test]
fn with_the_lock_on_the_vertex_selected_stays() {
    let (mut w, lock) = window(Some(true));
    let id = pencil_on_a_path(&mut w);
    click_at(&mut w, 6.0, 3.0);
    assert_eq!(points(&w)["vertex"], json!([0, 2]));
    let at = frame_of(&w, id);
    each_arrow_scrolls(&mut w, "a vertex");
    assert_eq!((frame_of(&w, id), points(&w)["vertex"].clone()), (at, json!([0, 2])), "it stays, and stays selected");
    assert_eq!(lock.asked(), 8, "once for each press");
    lock.set(false);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(frame_of(&w, id).2 > at.2, "off, the vertex goes right and the path is wider");
}

/// Page Up and Page Down go three quarters of the view, whatever is selected, with the lock on and off.
#[test]
fn the_page_keys_go_three_quarters_of_the_view_with_the_lock_on() {
    for (what, count) in [("nothing", 0), ("a shape", 1), ("shapes", 3)] {
        let (mut w, lock) = window(Some(true));
        let ids = selected(&mut w, count);
        run_command(&mut w, "view.zoom", json!({"percent": 400}));
        the_page_keys_scroll(&mut w, 0.75, what);
        assert_eq!(w.state().window_state()["selection"], json!(ids), "{what}: still selected");
        assert_eq!(lock.asked(), 2, "{what}: once for each press");
        lock.set(false);
        the_page_keys_scroll(&mut w, 0.75, &format!("off, {what}"));
    }
}

#[test]
fn the_page_keys_scroll_with_a_guide_and_with_a_vertex_selected() {
    let (mut guide, _lock) = window(Some(true));
    add_guide(&mut guide, "vertical", 4.0);
    click_at(&mut guide, 4.0, 6.5);
    assert!(guide.state().selected_guide_id().is_some());
    the_page_keys_scroll(&mut guide, 0.75, "a guide");
    let (mut vertex, _lock) = window(Some(true));
    pencil_on_a_path(&mut vertex);
    click_at(&mut vertex, 6.0, 3.0);
    assert_eq!(points(&vertex)["vertex"], json!([0, 2]));
    the_page_keys_scroll(&mut vertex, 0.75, "a vertex");
}

/// Off, Shift with an arrow moves the shape by a point of the screen, as ever, and scrolls nothing.
#[test]
fn with_the_lock_off_shift_with_an_arrow_moves_the_shape_by_a_point() {
    let (mut w, lock) = window(Some(true));
    let id = selected(&mut w, 1)[0];
    let (at, (left, _)) = (frame_of(&w, id), corner(&w));
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    near(corner(&w).0, left + STEP, "on, the view goes");
    assert_eq!(frame_of(&w, id), at, "on, the shape stays");
    lock.set(false);
    let was = corner(&w);
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    let moved = frame_of(&w, id).0 - at.0;
    assert!((moved - 1.0 / 96.0).abs() < 1e-4, "off, by a point of the screen: {moved}");
    assert_eq!(corner(&w), was);
}

/// Shift with an arrow moves a leg of a connector whose ends are both glued. With the lock on it scrolls, and the leg stays.
#[test]
fn with_the_lock_on_the_leg_of_a_connector_stays() {
    let (mut w, lock) = window(Some(true));
    let (a, b) = (legacy_drop(&mut w, "rectangle", 2.0, 3.0), legacy_drop(&mut w, "rectangle", 6.0, 5.0));
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let ends = json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}, "page": page});
    let connector = u32::try_from(w.state_mut().execute("connector.add", &ends).unwrap()["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[connector]);
    w.rest();
    let before = revision(&w);
    each_arrow_scrolls(&mut w, "a connector");
    lock.set(false);
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(revision(&w), before + 1, "off, the leg moves");
}

#[test]
fn each_press_of_one_frame_scrolls_one_step_and_the_system_is_asked_once() {
    let (mut w, lock) = window(Some(true));
    let id = selected(&mut w, 1)[0];
    let (at, (left, top)) = (frame_of(&w, id), corner(&w));
    assert_eq!(lock.asked(), 0);
    for pressed in [Key::ArrowRight, Key::ArrowRight, Key::ArrowUp, Key::ArrowRight] {
        press_in_one_frame(&mut w, pressed, Modifiers::NONE);
    }
    // One with Shift among them goes as far.
    press_in_one_frame(&mut w, Key::ArrowUp, Modifiers::SHIFT);
    w.step();
    assert_eq!(lock.asked(), 1, "one frame, one question");
    w.rest();
    near(corner(&w).0, left + 3.0 * STEP, "three to the right");
    near(corner(&w).1, top + 2.0 * STEP, "and two up");
    assert_eq!(frame_of(&w, id), at);
}

#[test]
fn the_system_is_asked_for_the_press_of_a_key_that_scrolls_and_in_no_frame_without_one() {
    let (mut w, lock) = window(Some(false));
    selected(&mut w, 1);
    for _ in 0..10 {
        w.step();
    }
    for other in [Key::Home, Key::End, Key::Escape] {
        key(&mut w, other, Modifiers::NONE);
    }
    assert_eq!(lock.asked(), 0, "no such key yet");
    selected(&mut w, 1);
    for (pressed, held) in [(Key::ArrowRight, Modifiers::NONE), (Key::ArrowRight, Modifiers::SHIFT), (Key::PageDown, Modifiers::NONE)] {
        key(&mut w, pressed, held);
        assert_eq!(lock.asked(), 1, "{held:?} {pressed:?}: for the press, and not for the release or the frames that follow");
    }
    // Ctrl with an arrow does nothing, with the lock and without.
    key(&mut w, Key::ArrowRight, Modifiers::CTRL);
    assert_eq!(lock.asked(), 0);
}

/// With nothing selected the arrows scroll in any case, with Shift too, and Alt scrolls nothing.
#[test]
fn with_nothing_selected_the_arrows_scroll_whatever_the_lock_says() {
    for on in [Some(true), Some(false), None] {
        let (mut w, lock) = window(on);
        for (pressed, right, up) in ARROWS {
            let (left, top) = corner(&w);
            key(&mut w, pressed, Modifiers::NONE);
            near(corner(&w).0, left + right, &format!("{on:?} {pressed:?}, across"));
            near(corner(&w).1, top + up, &format!("{on:?} {pressed:?}, up"));
        }
        assert_eq!((lock.asked(), said(&w)), (4, json!(on)));
        let left = corner(&w).0;
        key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
        near(corner(&w).0, left + STEP, &format!("{on:?}, with Shift"));
        let was = corner(&w);
        key(&mut w, Key::ArrowRight, Modifiers::ALT);
        assert_eq!(corner(&w), was, "{on:?}, with Alt");
    }
}

#[test]
fn a_system_that_cannot_tell_and_a_window_with_no_system_to_ask_leave_the_arrows_as_they_are() {
    let (asked, lock) = window(None);
    let none = edit_window_with([1280.0, 900.0], |app| app.with_scroll_lock(None));
    for mut w in [asked, none, edit_window_with([1280.0, 900.0], |app| app)] {
        let id = selected(&mut w, 1)[0];
        let (at, was) = (frame_of(&w, id), corner(&w));
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
        assert!(frame_of(&w, id).0 > at.0, "the shape moved");
        assert_eq!((corner(&w), said(&w)), (was, Value::Null));
    }
    assert_eq!(lock.asked(), 1, "the one that has a system asked it");
}

#[test]
fn the_window_says_what_the_system_last_said() {
    let (mut w, lock) = window(Some(true));
    selected(&mut w, 1);
    assert_eq!(said(&w), Value::Null, "nobody was asked yet");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(said(&w), json!(true));
    lock.set(false);
    assert_eq!(said(&w), json!(true), "it is asked at the next press");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(said(&w), json!(false));
    lock.on.set(None);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(said(&w), Value::Null, "and a system that can no longer tell is not known");
}

/// In an open text the arrows move the caret, whatever the lock says.
#[test]
fn in_an_open_text_the_arrows_move_the_caret() {
    let (mut w, lock) = window(Some(true));
    let id = selected(&mut w, 1)[0];
    turn_off(&mut w);
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().window_state()["editingText"], json!(true));
    type_text(&mut w, "ac");
    let was = corner(&w);
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    type_text(&mut w, "b");
    key(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!((corner(&w), lock.asked()), (was, 0));
    key(&mut w, Key::Escape, Modifiers::NONE);
    let doc = w.state().session().document().unwrap();
    assert_eq!(plain_text(doc, doc.pages.get(0).unwrap().id, id), "abc");
}

/// In the list of stencils, in a dialog and in an open menu the arrows are the list's, the dialog's and the menu's.
#[test]
fn in_a_list_a_dialog_and_a_menu_the_arrows_are_theirs() {
    let (mut w, lock) = window(Some(true));
    let id = selected(&mut w, 1)[0];
    let (at, was) = (frame_of(&w, id), corner(&w));
    let focus = |w: &Window| w.state().window_state()["shapesFocus"].clone();
    key(&mut w, Key::F6, Modifiers::NONE);
    for _ in 0..3 {
        key(&mut w, Key::Tab, Modifiers::NONE);
    }
    assert_eq!(focus(&w), json!("title:basic"), "the Shapes window has the keyboard");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(focus(&w), json!("title:flowchart"), "the next stencil of the list");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.state_mut().select(&[id]);
    run_command(&mut w, "window.zoomDialog", json!({}));
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    run_command(&mut w, "window.zoomDialog", json!({"close": true}));
    run_command(&mut w, "window.undoList", json!({}));
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::PageDown, Modifiers::NONE);
    assert!(w.state().window_state()["undoList"].is_object(), "the list beside Undo is still open");
    assert_eq!((frame_of(&w, id), corner(&w), lock.asked()), (at, was, 0));
}

/// Alt with an arrow clicks that arrow of AutoConnect, with the lock and without.
#[test]
fn alt_with_an_arrow_is_a_click_on_the_shapes_own_arrow() {
    let (mut w, lock) = window(Some(true));
    selected(&mut w, 1);
    let was = corner(&w);
    key(&mut w, Key::ArrowRight, Modifiers::ALT);
    assert!(shape_ids(&w).len() > 1, "a shape and a connector beside it");
    assert_eq!((corner(&w), lock.asked()), (was, 0));
}

/// AutoConnect has no arrow for several shapes, and leaves the key: Alt with an arrow moves them as the arrow alone does. With the lock on they stay.
#[test]
fn alt_with_an_arrow_that_would_move_several_shapes_scrolls_with_the_lock_on() {
    let (mut w, lock) = window(Some(true));
    selected(&mut w, 2);
    let (before, left) = (revision(&w), corner(&w).0);
    key(&mut w, Key::ArrowRight, Modifiers::ALT);
    near(corner(&w).0, left + STEP, "the view goes");
    assert_eq!(revision(&w), before, "and the shapes stay");
    lock.set(false);
    key(&mut w, Key::ArrowRight, Modifiers::ALT);
    assert_eq!(revision(&w), before + 1, "off, they move");
}

/// A release that comes alone, as when the key went down in another window, asks nothing and scrolls nothing.
#[test]
fn the_release_of_an_arrow_does_nothing() {
    let (mut w, lock) = window(Some(true));
    selected(&mut w, 1);
    let was = corner(&w);
    w.input_mut().events.push(Event::Key { key: Key::ArrowRight, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE });
    w.step();
    assert_eq!((corner(&w), lock.asked()), (was, 0));
}

/// A key ends what is on its way (`canvas/glide.rs`), and an arrow then scrolls one step from where the view was going: after a layout that moves the shapes, and after a press in the
/// Pan & Zoom pane that sends the view elsewhere.
#[test]
fn an_arrow_in_the_middle_of_a_glide_ends_it_and_scrolls_once() {
    let lock = Lock::default();
    lock.set(true);
    let host = Box::new(lock.clone());
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_clock(Clock::manual()).with_glides().with_scroll_lock(Some(host)));
    let ids = selected(&mut w, 2);
    open(&mut w, "pan_zoom");
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    let layout = |w: &mut Window| {
        w.state_mut().execute("shape.align", &json!({"page": 1, "ids": ids, "how": "left"})).unwrap();
        w.step();
    };
    let elsewhere = |w: &mut Window| {
        let picture = w.state().element("pane.pan_zoom.thumb").unwrap().rect;
        click(w, picture.right_bottom() - egui::vec2(12.0, 12.0));
    };
    for (what, send) in [("a layout", &layout as &dyn Fn(&mut Window)), ("a view", &elsewhere)] {
        send(&mut w);
        w.advance(Duration::from_millis(50));
        w.step();
        let gliding = |w: &Window| w.state().window_state()["transitions"]["gliding"].clone();
        assert_eq!(gliding(&w), json!(true), "{what} is on its way");
        let ((left, top), before) = (corner(&w), revision(&w));
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
        assert_eq!(gliding(&w), json!(false), "{what}: over");
        near(corner(&w).0, left + STEP / 2.0, &format!("{what}: one step at 200%"));
        near(corner(&w).1, top, what);
        assert_eq!((revision(&w), lock.asked()), (before, 1), "{what}: the shapes stay where the drawing has them");
    }
}

/// Zoom with the mouse wheel on: Scroll Lock changes what keys do, not the wheel, which still zooms about the pointer.
#[test]
fn with_the_lock_on_the_wheel_still_zooms() {
    let (mut w, lock) = window(Some(true));
    run_command(&mut w, "window.zoomWithWheel", json!({"on": true}));
    let at = w.state().element("canvas").unwrap().rect.center();
    let before = w.state().zoom();
    for _ in 0..3 {
        crate::support::move_to(&mut w, at);
    }
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: egui::vec2(0.0, 1.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Wheel,
    });
    for _ in 0..12 {
        w.step();
    }
    w.rest();
    assert!(w.state().zoom() > before, "{before} then {}", w.state().zoom());
    assert_eq!(lock.asked(), 0, "the wheel is no key that the lock changes");
}
