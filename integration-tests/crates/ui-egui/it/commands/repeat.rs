//! Repeat in the window: F4, Ctrl+Y and the button beside Undo
//! do the last action again. The pointer and the keyboard are given to egui as a person's would be, and what is checked is the document.

mod next_format;

use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{Rgb, look_of};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::os::OperatingSystem;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{click_at, drag_tile_to, drag_with, edit_window, frame_of, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::{open, type_in};
use crate::ribbon::keytips::{alt_tap, linux_window, typed};
use crate::support::{Rest, Window, click, controlled_with, mac_window, move_to, run_command};

/// A point of the landscape page with no shape near it.
const EMPTY: (f64, f64) = (10.0, 1.0);

fn repeat_key(w: &mut Window) {
    key(w, Key::F4, Modifiers::NONE);
}

fn redo_key(w: &mut Window) {
    key(w, Key::Y, ctrl());
}

fn undo_key(w: &mut Window) {
    key(w, Key::Z, ctrl());
}

/// The number of steps Undo can take back.
fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The names of the steps Undo would take back, the next one first.
fn names(w: &Window) -> Vec<String> {
    w.state().session().history().map(|h| h.undo_labels().map(str::to_owned).collect()).unwrap_or_default()
}

/// The words of the button beside Undo, which is what a screen reader says too.
fn says(w: &Window, words: &str) -> bool {
    w.query_by_role_and_label(Role::Button, words).is_some()
}

/// Whether the button beside Undo can be pressed.
fn button_on(w: &Window) -> bool {
    w.state().element("qat.Redo").is_some_and(|element| element.enabled)
}

fn press_button(w: &mut Window) {
    let at = w.state().element("qat.Redo").expect("the button is drawn").rect.center();
    click(w, at);
    w.rest();
}

/// The text of shape `id` of the first page.
fn text(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    shown_text_view(doc, doc.pages.get(0).unwrap().id, id).unwrap().chars
}

fn selected(w: &Window) -> Vec<u32> {
    w.state().selection().to_vec()
}

fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

/// The middle of shape `id`, in inches.
fn centre(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// Draws a rectangle with the Rectangle tool (Ctrl+8) from `from` to `to`, and leaves the tool.
fn draw_rectangle(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> u32 {
    key(w, Key::Num8, ctrl());
    drag_with(w, from, to, Modifiers::NONE);
    key(w, Key::Escape, Modifiers::NONE);
    *shape_ids(w).last().expect("a rectangle was drawn")
}

/// Puts a rectangle on the page with a command of the window, as a person's gesture does.
fn drop_rectangle(w: &mut Window, x: f64, y: f64) -> u32 {
    let page = w.state_mut().current_page().unwrap();
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": y}));
    *shape_ids(w).last().unwrap()
}

/// Draws a rectangle by the command a tool's gesture sends, as a person's gesture does.
fn drawn(w: &mut Window) -> u32 {
    let page = w.state_mut().current_page().unwrap();
    run_command(w, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]}));
    *shape_ids(w).last().unwrap()
}

/// Types `words` into shape `id` in the text box F2 opens, and closes it with Escape.
fn type_into(w: &mut Window, id: u32, words: &str) {
    select(w, &[id]);
    key(w, Key::F2, Modifiers::NONE);
    type_text(w, words);
    key(w, Key::Escape, Modifiers::NONE);
    assert_eq!(text(w, id), words, "the fixture: the words are typed");
}

#[test]
fn with_nothing_done_the_button_says_it_cannot_and_the_keys_do_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    assert!(says(&w, "Can't Repeat") && !button_on(&w));
    let before = steps(&w);
    repeat_key(&mut w);
    redo_key(&mut w);
    assert!(shape_ids(&w).is_empty() && steps(&w) == before);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drawn_rectangle_comes_again_at_the_same_place_on_top_whatever_is_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    let other = drop_rectangle(&mut w, 7.0, 6.0);
    let first = draw_rectangle(&mut w, (1.0, 1.0), (3.0, 2.0));
    let (x, y) = centre(&w, other);
    click_at(&mut w, x, y);
    assert_eq!(selected(&w), [other], "another shape is selected");
    assert!(says(&w, "Repeat Add Rectangle") && button_on(&w), "{:?}", names(&w));
    let before = steps(&w);
    repeat_key(&mut w);
    let ids = shape_ids(&w);
    let again = *ids.last().unwrap();
    assert_eq!(ids, [other, first, again], "one more, on top");
    assert!(close(centre(&w, again), centre(&w, first)) && frame_of(&w, again) == frame_of(&w, first), "the same place and size");
    assert_eq!(selected(&w), [again], "it is selected");
    assert_eq!((steps(&w), names(&w)[0].as_str()), (before + 1, "Add Rectangle"), "one step, with the name of the action");
    assert!(says(&w, "Repeat Add Rectangle"));
    // Each repeat is undone alone, and the button repeats as F4 does.
    press_button(&mut w);
    assert_eq!(shape_ids(&w).len(), 4);
    undo_key(&mut w);
    assert_eq!(shape_ids(&w), ids);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drawn_rectangle_comes_at_the_same_place_on_another_page() {
    let mut w = edit_window([1280.0, 900.0]);
    let first = draw_rectangle(&mut w, (1.0, 1.0), (3.0, 2.0));
    let frame = frame_of(&w, first);
    run_command(&mut w, "page.add", json!({}));
    let second = w.state().session().document().unwrap().pages.get(1).unwrap().id;
    // The page added is a step of its own, which is not the recorded one: draw on the first page again, then show the other.
    let one = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "page.select", json!({"id": one}));
    let drawn = draw_rectangle(&mut w, (1.0, 1.0), (3.0, 2.0));
    assert!(frame_of(&w, drawn) == frame);
    run_command(&mut w, "page.select", json!({"id": second}));
    assert!(says(&w, "Repeat Add Rectangle"), "a change of page is not the last action: {:?}", names(&w));
    repeat_key(&mut w);
    let doc = w.state().session().document().unwrap();
    let there: Vec<u32> = doc.pages.get(1).unwrap().shapes.iter().map(|s| s.id).collect();
    assert_eq!(there.len(), 1);
    let at = diacraft_engine::draw::shape_frame(doc, second, there[0]).unwrap();
    assert_eq!((at.x, at.y, at.width, at.height), frame);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_shape_dropped_from_a_stencil_is_not_done_again() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    assert!(says(&w, "Can't Repeat") && !button_on(&w), "{:?}", names(&w));
    repeat_key(&mut w);
    redo_key(&mut w);
    assert_eq!(shape_ids(&w).len(), 1);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_copy_by_a_drag_with_ctrl_goes_on_by_the_same_way() {
    let mut w = edit_window([1280.0, 900.0]);
    let first = drop_rectangle(&mut w, 2.0, 5.0);
    let middle = centre(&w, first);
    drag_with(&mut w, middle, (middle.0 + 1.0, middle.1), ctrl());
    let dragged = shape_ids(&w);
    assert_eq!(dragged.len(), 2, "the fixture: a copy by a drag");
    for _ in 0..3 {
        repeat_key(&mut w);
    }
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 5, "{:?}", names(&w));
    for (at, id) in ids.iter().enumerate() {
        assert!((centre(&w, *id).0 - (middle.0 + at as f64)).abs() < 1.0e-6, "copy {at} is {at} in further: {:?}", centre(&w, *id));
        assert!((centre(&w, *id).1 - middle.1).abs() < 1.0e-6);
    }
    undo_key(&mut w);
    assert_eq!(shape_ids(&w).len(), 4, "one Undo takes the last copy away");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_duplicate_and_a_paste_make_one_copy_more() {
    let mut w = edit_window([1280.0, 900.0]);
    let first = drop_rectangle(&mut w, 2.0, 5.0);
    select(&mut w, &[first]);
    key(&mut w, Key::D, ctrl());
    assert_eq!(shape_ids(&w).len(), 2);
    let name = names(&w)[0].clone();
    repeat_key(&mut w);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3);
    assert_eq!(names(&w)[0], name);
    assert_eq!(selected(&w), [ids[2]]);
    run_command(&mut w, "clipboard.copy", json!({}));
    run_command(&mut w, "clipboard.paste", json!({}));
    let pasted = shape_ids(&w);
    assert_eq!(pasted.len(), 4, "the fixture: a paste, {:?}", names(&w));
    let name = names(&w)[0].clone();
    repeat_key(&mut w);
    let more = shape_ids(&w);
    assert_eq!(more.len(), 5);
    assert_eq!(names(&w)[0], name, "the step of a repeated paste is a Paste");
    let step = (centre(&w, more[3]).0 - centre(&w, more[2]).0, centre(&w, more[3]).1 - centre(&w, more[2]).1);
    let again = (centre(&w, more[4]).0 - centre(&w, more[3]).0, centre(&w, more[4]).1 - centre(&w, more[3]).1);
    assert!(close(step, again), "a step further by the same way: {step:?} {again:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn typed_words_go_into_every_shape_selected_in_place_of_theirs() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    let b = drop_rectangle(&mut w, 5.0, 6.0);
    let c = drop_rectangle(&mut w, 8.0, 6.0);
    type_into(&mut w, b, "Old");
    type_into(&mut w, a, "Quay");
    let name = names(&w)[0].clone();
    assert!(says(&w, &format!("Repeat {name}")), "{:?}", names(&w));
    select(&mut w, &[b]);
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(text(&w, b), "Quay");
    assert_eq!((steps(&w), names(&w)[0].clone()), (before + 1, name.clone()));
    select(&mut w, &[b, c]);
    repeat_key(&mut w);
    assert_eq!((text(&w, b), text(&w, c)), ("Quay".to_owned(), "Quay".to_owned()));
    assert_eq!(steps(&w), before + 2, "one step for both");
    undo_key(&mut w);
    assert_eq!(text(&w, c), "", "one Undo takes the repeat back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn words_with_nothing_selected_change_nothing_and_say_why_and_stay() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    let c = drop_rectangle(&mut w, 8.0, 6.0);
    type_into(&mut w, a, "Quay");
    click_at(&mut w, EMPTY.0, EMPTY.1);
    assert!(selected(&w).is_empty());
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before, "no step");
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.to_lowercase().contains("nothing is selected"), "{notice}");
    select(&mut w, &[c]);
    repeat_key(&mut w);
    assert_eq!(text(&w, c), "Quay", "the record stayed");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_locked_text_refuses_the_words_with_no_step_and_the_record_stays() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    let b = drop_rectangle(&mut w, 5.0, 6.0);
    let c = drop_rectangle(&mut w, 8.0, 6.0);
    run_command(&mut w, "shape.protect", json!({"ids": [b], "locks": {"text_edit": true}}));
    type_into(&mut w, a, "Quay");
    select(&mut w, &[b]);
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!((steps(&w), text(&w, b)), (before, String::new()));
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("LockTextEdit"), "{notice}");
    select(&mut w, &[c]);
    repeat_key(&mut w);
    assert_eq!(text(&w, c), "Quay");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn after_delete_the_button_says_it_cannot_and_after_undo_it_redoes() {
    let mut w = edit_window([1280.0, 900.0]);
    let first = draw_rectangle(&mut w, (1.0, 1.0), (3.0, 2.0));
    select(&mut w, &[first]);
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(shape_ids(&w).is_empty());
    assert!(says(&w, "Can't Repeat") && !button_on(&w), "{:?}", names(&w));
    repeat_key(&mut w);
    redo_key(&mut w);
    assert!(shape_ids(&w).is_empty());
    undo_key(&mut w);
    assert!(says(&w, "Redo Delete"), "something to redo");
    repeat_key(&mut w);
    assert_eq!(shape_ids(&w), [first], "F4 does nothing while something can be redone");
    assert_eq!(w.state().notice(), None, "and says nothing");
    redo_key(&mut w);
    assert!(shape_ids(&w).is_empty(), "Ctrl+Y redoes");
    assert!(says(&w, "Can't Repeat"), "Delete is the last step again");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_undo_and_a_redo_give_the_last_action_back() {
    let mut w = edit_window([1280.0, 900.0]);
    draw_rectangle(&mut w, (1.0, 1.0), (3.0, 2.0));
    undo_key(&mut w);
    assert!(says(&w, "Redo Add Rectangle"));
    repeat_key(&mut w);
    assert!(shape_ids(&w).is_empty(), "F4 does nothing");
    redo_key(&mut w);
    assert_eq!(shape_ids(&w).len(), 1, "Ctrl+Y brings the rectangle back");
    assert!(says(&w, "Repeat Add Rectangle"));
    redo_key(&mut w);
    assert_eq!(shape_ids(&w).len(), 2, "Ctrl+Y once more: a second one");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_refused_command_and_a_drag_back_to_its_start_record_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    let first = draw_rectangle(&mut w, (1.0, 1.0), (3.0, 2.0));
    let page = w.state_mut().current_page().unwrap();
    assert!(w.state_mut().execute("shape.drop", &json!({"master": "no such master", "page": page, "x": 1.0, "y": 1.0})).is_err());
    w.rest();
    let middle = centre(&w, first);
    drag_with(&mut w, middle, middle, ctrl());
    assert_eq!(shape_ids(&w).len(), 1, "a drag that ends where it began copies nothing");
    assert!(says(&w, "Repeat Add Rectangle"), "{:?}", names(&w));
    repeat_key(&mut w);
    assert_eq!(shape_ids(&w).len(), 2);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_program_s_step_after_it_means_it_cannot() {
    let (mut w, tx) = controlled_with(|app| app);
    crate::support::call(&mut w, &tx, "engine.execute", json!({"command": "file.new"})).unwrap();
    w.rest();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    drawn(&mut w);
    assert!(says(&w, "Repeat Add Rectangle"), "a person's step: {:?}", names(&w));
    let params = json!({"command": "shape.drop", "params": {"master": "rectangle", "page": page, "x": 5.0, "y": 5.0}});
    crate::support::call(&mut w, &tx, "engine.execute", params).unwrap();
    w.rest();
    assert!(says(&w, "Can't Repeat") && !button_on(&w), "a program's step: {:?}", names(&w));
    repeat_key(&mut w);
    assert_eq!(shape_ids(&w).len(), 2);
    // One Undo and one Redo of the program's step: still nothing to repeat.
    undo_key(&mut w);
    redo_key(&mut w);
    assert!(says(&w, "Can't Repeat"), "{:?}", names(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drawing_keeps_its_own_record_and_an_opened_one_has_none() {
    let mut w = edit_window([1280.0, 900.0]);
    draw_rectangle(&mut w, (1.0, 1.0), (3.0, 2.0));
    w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).unwrap();
    w.rest();
    assert!(says(&w, "Can't Repeat"), "another drawing in front");
    repeat_key(&mut w);
    assert!(shape_ids(&w).is_empty());
    run_command(&mut w, "window.showView", json!({"view": 1}));
    assert!(says(&w, "Repeat Add Rectangle"), "the first drawing has its record");
    run_command(&mut w, "file.new", json!({}));
    assert!(says(&w, "Can't Repeat"), "a new drawing: {:?}", names(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn key_tip_3_repeats_once_nothing_is_to_be_redone() {
    let mut w = linux_window([1280.0, 900.0]);
    drawn(&mut w);
    let before = shape_ids(&w).len();
    alt_tap(&mut w);
    typed(&mut w, Key::Num3, "3");
    assert_eq!(shape_ids(&w).len(), before + 1, "{:?}", names(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_mac_repeats_with_command_y_and_f4() {
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = mac_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    assert_eq!(w.ctx.os(), OperatingSystem::Mac);
    drawn(&mut w);
    let command = Modifiers { mac_cmd: true, command: true, ..Modifiers::NONE };
    key(&mut w, Key::Y, command);
    assert_eq!(shape_ids(&w).len(), 2, "{:?}", names(&w));
    repeat_key(&mut w);
    assert_eq!(shape_ids(&w).len(), 3);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn while_a_text_is_open_the_keys_stay_with_the_text() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    select(&mut w, &[a]);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Qu");
    repeat_key(&mut w);
    redo_key(&mut w);
    assert!(w.state().edited_text().is_some(), "the box stays open");
    assert_eq!(shape_ids(&w).len(), 1);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(text(&w, a), "Qu");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The angle of shape `id` of the first page.
fn angle_of(w: &Window, id: u32) -> f64 {
    let doc = w.state().session().document().unwrap();
    diacraft_engine::draw::shape_frame(doc, doc.pages.get(0).unwrap().id, id).unwrap().angle
}

fn fill_of(w: &Window, id: u32) -> Option<Rgb> {
    let doc = w.state().session().document().unwrap();
    look_of(doc, doc.pages.get(0).unwrap().id, &[id]).unwrap().remove(0).fill
}

#[test]
fn a_fill_is_done_again_on_what_is_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    let b = drop_rectangle(&mut w, 5.0, 6.0);
    select(&mut w, &[a]);
    run_command(&mut w, "format.shape", json!({"fill": "#FF0000"}));
    select(&mut w, &[b]);
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!((fill_of(&w, b), steps(&w)), (fill_of(&w, a), before + 1), "{:?}", names(&w));
    click_at(&mut w, EMPTY.0, EMPTY.1);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before + 2, "with nothing selected, a fill sets the next shape's fill");
    assert!(w.state().notice().is_none(), "and does not refuse it: {:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_move_a_flip_and_a_turn_by_a_key_are_not_done_again() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 3.0, 5.0);
    for (name, keys) in [("an arrow key", (Key::ArrowRight, Modifiers::NONE)), ("Ctrl+L", (Key::L, ctrl())), ("Ctrl+H", (Key::H, ctrl()))] {
        drawn(&mut w);
        select(&mut w, &[a]);
        let before = steps(&w);
        key(&mut w, keys.0, keys.1);
        assert_eq!(steps(&w), before + 1, "the fixture: {name} made a step, {:?}", names(&w));
        assert!(says(&w, "Can't Repeat") && !button_on(&w), "{name}: {:?}", names(&w));
        repeat_key(&mut w);
        assert_eq!(steps(&w), before + 1, "{name}");
    }
    let start = centre(&w, a);
    drag_with(&mut w, start, (start.0 + 1.0, start.1), Modifiers::NONE);
    assert!(says(&w, "Can't Repeat"), "a drag: {:?}", names(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_size_sent_in_a_batch_by_a_handle_is_not_done_again() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 2.0, 6.0);
    select(&mut w, &[a]);
    let size = json!({"command": "shape.size", "params": {"ids": [a], "width": 2.0, "page": 1}});
    run_command(&mut w, "command.batch", json!({"commands": [size], "label": "Size Object"}));
    assert!(says(&w, "Can't Repeat") && !button_on(&w), "{:?}", names(&w));
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_angle_typed_in_size_and_position_is_done_again_on_what_is_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_rectangle(&mut w, 3.0, 5.0);
    let b = drop_rectangle(&mut w, 6.0, 5.0);
    open(&mut w, "size_position");
    select(&mut w, &[a]);
    let typed_before = steps(&w);
    type_in(&mut w, "pane.size.angle", "30");
    assert_eq!(steps(&w), typed_before + 1, "the fixture: the pane turned A, {:?}", names(&w));
    select(&mut w, &[b]);
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before + 1, "{:?}", names(&w));
    assert!(
        angle_of(&w, a) != 0.0 && (angle_of(&w, a) - angle_of(&w, b)).abs() < 1.0e-9,
        "B is turned as A is: {} {}",
        angle_of(&w, a),
        angle_of(&w, b)
    );
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_connector_style_on_a_box_is_refused_in_its_own_words_with_no_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = w.state_mut().current_page().unwrap();
    run_command(&mut w, "connector.add", json!({"from": {"x": 1.0, "y": 1.0}, "to": {"x": 3.0, "y": 2.0}, "page": page}));
    let line = *shape_ids(&w).last().unwrap();
    let boxed = drop_rectangle(&mut w, 6.0, 6.0);
    run_command(&mut w, "connector.style", json!({"style": "curved", "ids": [line], "page": page}));
    select(&mut w, &[boxed]);
    let before = steps(&w);
    repeat_key(&mut w);
    assert_eq!(steps(&w), before, "{:?}", names(&w));
    assert!(w.state().notice().is_some_and(|words| !words.is_empty()));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the button's three states, light and dark, for a person to look at.
#[test]
#[ignore = "writes pictures of Repeat's button to REPEAT_DUMP, for a person to look at"]
fn a_look_at_the_repeat_button() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("REPEAT_DUMP").expect("REPEAT_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 720.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let shot = |w: &mut Window, name: &str| {
            let at = w.state().element("qat.Redo").unwrap().rect.center();
            move_to(w, at);
            for _ in 0..90 {
                w.step();
            }
            save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        };
        shot(&mut w, "cant-repeat");
        drawn(&mut w);
        shot(&mut w, "repeat");
        run_command(&mut w, "edit.undo", json!({}));
        shot(&mut w, "redo");
    }
}
