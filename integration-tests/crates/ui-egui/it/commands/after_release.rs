//! A key, a paste or text that comes after the button of a drag is let go, in the same frame's input, acts on what the drag made: it waits for the next
//! frame. On a large drawing, whose frame takes some tenths of a second, the release and the key arrive together.

use std::path::{Path, PathBuf};

use diacraft_engine::Session;
use diacraft_engine::draw::shape_frame;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::select;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use serde_json::json;

use crate::edit::one_frame::{button, drag_events, hover, in_one_frame, points, steps};
use crate::edit::text::editing::{at, drag_with, edit_window, frame_of, legacy_drop, shape_ids, three_shapes};
use crate::support::{Rest, TempDir, Window, move_to, run_command, stepped_window};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// A key that goes down and comes up.
fn key(key: Key, modifiers: Modifiers) -> [Event; 2] {
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers })
}

fn ctrl_s() -> [Event; 2] {
    key(Key::S, Modifiers::COMMAND)
}

/// The release at `at`, then the keys: one frame's input.
fn release_and(at: Pos2, keys: impl IntoIterator<Item = Event>) -> Vec<Event> {
    std::iter::once(button(at, false)).chain(keys).collect()
}

/// Presses at `from` and moves to `to`, a frame each, the button left down.
fn drag_and_hold(w: &mut Window, from: Pos2, to: Pos2) {
    hover(w, from);
    w.input_mut().events.push(button(from, true));
    w.step();
    for step in 1..=4 {
        move_to(w, from + (to - from) * (step as f32 / 4.0));
    }
}

/// Writes the drawing of the window to a file, so that Ctrl+S writes it there. → the file, and the folder that goes with it.
fn saved(w: &mut Window) -> (PathBuf, TempDir) {
    let folder = TempDir::new("after-release");
    let file = folder.file("plan.diacraft");
    run_command(w, "file.save_as", json!({"path": file.to_str().unwrap()}));
    assert!(!w.state().is_dirty(), "the drawing is saved before the drag");
    (file, folder)
}

/// The drawing in `file`, opened as a person would.
fn read_back(file: &Path) -> Session {
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    session
}

fn frames_in(session: &Session) -> Vec<(u32, (f64, f64, f64, f64))> {
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes
        .iter()
        .map(|shape| {
            let f = shape_frame(doc, page.id, shape.id).unwrap();
            (shape.id, (f.x, f.y, f.width, f.height))
        })
        .collect()
}

fn corners_in(session: &Session) -> Vec<(u32, [(f64, f64); 4])> {
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes.iter().map(|s| (s.id, diacraft_engine::draw::shape_corners(doc, page.id, s.id).unwrap())).collect()
}

fn joins_in(session: &Session) -> Vec<(u32, Option<u32>, u32)> {
    let page = session.document().unwrap().pages.get(0).unwrap();
    page.connects.iter().map(|c| (c.from_sheet, c.from_part, c.to_sheet)).collect()
}

/// The file holds what the window shows: every shape where it is, turned and sized as it is, and every glue.
fn assert_file_has_the_window(w: &Window, file: &Path) {
    let on_disk = read_back(file);
    assert_eq!(frames_in(&on_disk), frames_in(w.state().session()), "the frames of the file are those of the window");
    assert_eq!(corners_in(&on_disk), corners_in(w.state().session()), "and the corners");
    assert_eq!(joins_in(&on_disk), joins_in(w.state().session()), "and the glue");
}

fn assert_saved_and_said(w: &Window, file: &Path) {
    assert!(!w.state().is_dirty(), "the star is gone: {}", w.state().window_title());
    assert!(!w.state().window_title().starts_with('*'), "{}", w.state().window_title());
    let notice = w.state().notice().unwrap_or_default();
    assert!(notice.starts_with("Saved plan.diacraft"), "the notice says it was saved: {notice:?}");
    assert_file_has_the_window(w, file);
}

#[test]
fn a_box_dragged_and_ctrl_s_in_the_frame_of_the_release_saves_the_move() {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (file, _folder) = saved(&mut w);
    let start = frame_of(&w, id);
    let (from, to) = points(&w, (3.0, 6.0), (6.0, 4.0));
    drag_and_hold(&mut w, from, to);

    in_one_frame(&mut w, release_and(to, ctrl_s()));

    assert_ne!(frame_of(&w, id), start, "the shape moved");
    assert_saved_and_said(&w, &file);
}

#[test]
fn ctrl_z_in_the_frame_of_the_release_takes_the_move_back_and_redo_brings_it() {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (start, before) = (frame_of(&w, id), steps(&w));
    let (from, to) = points(&w, (3.0, 6.0), (6.0, 4.0));
    drag_and_hold(&mut w, from, to);

    in_one_frame(&mut w, release_and(to, key(Key::Z, Modifiers::COMMAND)));

    assert_eq!(shape_ids(&w), [id], "only the move was taken back, not the step before it");
    assert_eq!(frame_of(&w, id), start, "the move was taken back");
    assert_eq!(steps(&w), before);
    run_command(&mut w, "edit.redo", json!({}));
    assert_ne!(frame_of(&w, id), start, "Redo brings the move");
    assert_eq!(steps(&w), before + 1);
}

#[test]
fn a_shape_drawn_with_a_tool_and_ctrl_s_in_the_frame_of_the_release_is_in_the_file() {
    let mut w = edit_window(WIDE);
    let (file, _folder) = saved(&mut w);
    run_command(&mut w, "tool.rectangle", json!({}));
    let (from, to) = points(&w, (2.0, 6.0), (4.0, 4.0));
    drag_and_hold(&mut w, from, to);

    in_one_frame(&mut w, release_and(to, ctrl_s()));

    assert_eq!(shape_ids(&w).len(), 1, "the rectangle is drawn");
    assert_saved_and_said(&w, &file);
}

#[test]
fn a_resize_and_ctrl_s_in_the_frame_of_the_release_saves_the_new_size() {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    w.state_mut().select(&[id]);
    w.rest();
    let (file, _folder) = saved(&mut w);
    let start = frame_of(&w, id);
    // The rectangle is 1.5 by 1 about (3, 6): its east handle is at (3.75, 6).
    let (from, to) = points(&w, (3.75, 6.0), (5.0, 6.0));
    drag_and_hold(&mut w, from, to);

    in_one_frame(&mut w, release_and(to, ctrl_s()));

    assert!(frame_of(&w, id).2 > start.2 + 0.5, "the shape is wider");
    assert_saved_and_said(&w, &file);
}

#[test]
fn a_turn_and_ctrl_s_in_the_frame_of_the_release_saves_the_angle() {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    w.state_mut().select(&[id]);
    w.rest();
    let (file, _folder) = saved(&mut w);
    let before = corners_in(w.state().session());
    let handle = at(&w, 3.0, 6.5) - vec2(0.0, select::ROTATE_CENTRE);
    let to = at(&w, 5.0, 6.0);
    drag_and_hold(&mut w, handle, to);

    in_one_frame(&mut w, release_and(to, ctrl_s()));

    assert_ne!(corners_in(w.state().session()), before, "the shape turned");
    assert_saved_and_said(&w, &file);
}

#[test]
fn a_connectors_end_dragged_to_a_shape_and_ctrl_s_in_the_frame_of_the_release_saves_the_glue() {
    let mut w = edit_window(WIDE);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "tool.connector", json!({}));
    drag_with(&mut w, (3.0, 6.0), (7.0, 6.0), Modifiers::NONE);
    let connector = shape_ids(&w)[3];
    run_command(&mut w, "tool.pointer", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [connector]}));
    let (file, _folder) = saved(&mut w);
    let end = w.state().connector_end_point(connector, true).expect("an end handle");
    let to = at(&w, 5.0, 3.5);
    drag_and_hold(&mut w, end, to);

    in_one_frame(&mut w, release_and(to, ctrl_s()));

    let glued = joins_in(w.state().session());
    assert!(glued.iter().any(|(from, _, target)| *from == connector && *target == ids[2]), "the end is glued to the ellipse: {glued:?}");
    assert_saved_and_said(&w, &file);
}

#[test]
fn delete_in_the_frame_of_the_release_deletes_the_shape_at_its_new_place() {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (start, before) = (frame_of(&w, id), steps(&w));
    let (from, to) = points(&w, (3.0, 6.0), (6.0, 4.0));
    drag_and_hold(&mut w, from, to);

    in_one_frame(&mut w, release_and(to, key(Key::Delete, Modifiers::NONE)));

    assert!(shape_ids(&w).is_empty(), "the shape is deleted");
    assert_eq!(steps(&w), before + 2, "the move, then the deletion");
    run_command(&mut w, "edit.undo", json!({}));
    assert_ne!(frame_of(&w, id), start, "it comes back where the drag let it go");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(frame_of(&w, id), start);
}

#[test]
fn an_arrow_key_in_the_frame_of_the_release_nudges_the_shape_at_its_new_place() {
    let mut slow = edit_window(WIDE);
    let dragged = legacy_drop(&mut slow, "rectangle", 3.0, 6.0);
    drag_with(&mut slow, (3.0, 6.0), (6.0, 4.0), Modifiers::NONE);
    let landed = frame_of(&slow, dragged);

    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (start, before) = (frame_of(&w, id), steps(&w));
    let (from, to) = points(&w, (3.0, 6.0), (6.0, 4.0));
    drag_and_hold(&mut w, from, to);

    in_one_frame(&mut w, release_and(to, key(Key::ArrowRight, Modifiers::NONE)));

    assert_eq!(steps(&w), before + 2, "the move, then the nudge");
    let nudged = frame_of(&w, id);
    assert!(nudged.0 > landed.0 && (nudged.1 - landed.1).abs() < 1e-9, "nudged to the right from where it was let go: {nudged:?} {landed:?}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(frame_of(&w, id), landed);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(frame_of(&w, id), start);
}

#[test]
fn a_key_that_stands_before_the_release_is_done_while_the_button_is_down() {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (file, _folder) = saved(&mut w);
    let start = frame_of(&w, id);
    let (from, to) = points(&w, (3.0, 6.0), (6.0, 4.0));
    drag_and_hold(&mut w, from, to);

    let mut events: Vec<Event> = ctrl_s().to_vec();
    events.push(button(to, false));
    in_one_frame(&mut w, events);

    assert_ne!(frame_of(&w, id), start, "the drag was made after the save");
    assert!(w.state().is_dirty(), "the file is older than the drawing, as it is by hand");
    assert_eq!(frames_in(&read_back(&file)), [(id, start)]);
}

/// A drag with a press that carries no key, then the frame's events: the last move, what `events` says, the release.
fn drag_then(events: impl FnOnce(Pos2) -> Vec<Event>) -> (Window, PathBuf, TempDir) {
    let mut w = edit_window(WIDE);
    legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (file, folder) = saved(&mut w);
    let (from, to) = points(&w, (3.0, 6.0), (6.0, 4.0));
    drag_and_hold(&mut w, from, to);
    in_one_frame(&mut w, events(to));
    (w, file, folder)
}

#[test]
fn ctrl_that_goes_down_before_the_release_copies_and_ctrl_s_saves_both() {
    let (w, file, _folder) = drag_then(|to| {
        let mut events = vec![Event::ModifiersChanged(Modifiers::COMMAND), button(to, false)];
        events.extend(ctrl_s());
        events
    });

    assert_eq!(shape_ids(&w).len(), 2, "Ctrl was down at the release: the drag copies");
    assert_saved_and_said(&w, &file);
}

#[test]
fn ctrl_that_goes_down_after_the_release_copies_nothing_and_saves_the_move() {
    let (w, file, _folder) = drag_then(|to| {
        let mut events = vec![button(to, false), Event::ModifiersChanged(Modifiers::COMMAND)];
        events.extend(ctrl_s());
        events
    });

    assert_eq!(shape_ids(&w).len(), 1, "Ctrl was not down at the release: nothing is copied");
    assert_saved_and_said(&w, &file);
}

#[test]
fn ctrl_that_is_let_go_after_the_release_still_copies() {
    let mut w = edit_window(WIDE);
    legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (from, to) = points(&w, (3.0, 6.0), (6.0, 4.0));
    w.input_mut().events.push(Event::ModifiersChanged(Modifiers::COMMAND));
    drag_and_hold(&mut w, from, to);

    in_one_frame(&mut w, vec![button(to, false), Event::ModifiersChanged(Modifiers::NONE)]);

    assert_eq!(shape_ids(&w).len(), 2, "the copy of the drag that Ctrl was held for");
}

#[test]
fn a_letter_in_the_frame_of_a_click_of_the_text_tool_is_typed_into_the_box() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "tool.text", json!({}));
    let pos = at(&w, 4.0, 5.0);
    hover(&mut w, pos);
    let mut events = vec![button(pos, true), button(pos, false)];
    events.extend(key(Key::X, Modifiers::NONE));
    events.insert(3, Event::Text("x".to_owned()));

    in_one_frame(&mut w, events);

    assert_eq!(w.state().edited_text(), Some("x"), "the click opened a text box, and the letter is in it");
}

#[test]
fn two_drags_and_two_keys_in_one_frame_act_in_order() {
    let mut w = edit_window(WIDE);
    let first = legacy_drop(&mut w, "rectangle", 2.0, 6.0);
    let second = legacy_drop(&mut w, "rectangle", 2.0, 3.0);
    let (start_first, start_second, before) = (frame_of(&w, first), frame_of(&w, second), steps(&w));
    let (from, to) = points(&w, (2.0, 6.0), (7.0, 6.0));
    let (again, on) = points(&w, (2.0, 3.0), (7.0, 3.0));
    hover(&mut w, from);
    let mut events = drag_events(from, to);
    events.extend(key(Key::ArrowRight, Modifiers::NONE));
    events.push(Event::PointerMoved(again));
    events.extend(drag_events(again, on));
    events.extend(key(Key::ArrowDown, Modifiers::NONE));

    in_one_frame(&mut w, events);

    assert_eq!(steps(&w), before + 4, "a drag, a key, a drag, a key");
    let (nudged_first, nudged_second) = (frame_of(&w, first), frame_of(&w, second));
    run_command(&mut w, "edit.undo", json!({}));
    let dragged_second = frame_of(&w, second);
    assert!(dragged_second.1 > nudged_second.1, "the last step is the second shape's nudge down");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(frame_of(&w, second), start_second, "then its drag");
    run_command(&mut w, "edit.undo", json!({}));
    let dragged_first = frame_of(&w, first);
    assert!(dragged_first.0 < nudged_first.0, "then the first shape's nudge to the right");
    assert_ne!(dragged_first, start_first);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(frame_of(&w, first), start_first, "then its drag");
}

/// A window on a drawing whose frames are more than a second apart, so that two clicks in two frames are two clicks and no double click.
fn slow_window() -> Window {
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = stepped_window(app, WIDE, 1.1);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w
}

/// The two clicks of a double click, at `pos`.
fn double_click(pos: Pos2) -> Vec<Event> {
    [true, false, true, false]
        .map(|pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE })
        .to_vec()
}

#[test]
fn a_double_click_in_one_frame_or_in_two_opens_the_text() {
    let mut w = edit_window(WIDE);
    legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let pos = at(&w, 3.0, 6.0);
    hover(&mut w, pos);
    w.input_mut().events.extend(double_click(pos));
    w.step();
    assert!(w.state().edited_text().is_some(), "one frame's two clicks are a double click");

    let mut w = edit_window(WIDE);
    legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let pos = at(&w, 3.0, 6.0);
    hover(&mut w, pos);
    for half in double_click(pos).chunks(2) {
        w.input_mut().events.extend(half.iter().cloned());
        w.step();
    }
    assert!(w.state().edited_text().is_some(), "and so are two frames of one click each, a moment apart");
}

#[test]
fn a_double_click_and_a_letter_in_one_slow_frame_open_the_box_and_type_into_it() {
    let mut w = slow_window();
    legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let pos = at(&w, 3.0, 6.0);
    hover(&mut w, pos);
    let mut events = double_click(pos);
    events.extend(key(Key::X, Modifiers::NONE));
    events.insert(5, Event::Text("x".to_owned()));

    in_one_frame(&mut w, events);

    assert_eq!(w.state().edited_text(), Some("x"), "the two clicks are still a double click, and the letter is in the box");
}
