//! The list beside Undo: the steps it shows, how the pointer and the keys mark them, and what one press
//! takes back. The pointer and the keys are given to egui as a person's would be.

use diacraft_engine::EngineError;
use egui::accesskit::{Live, Role, Toggled};
use egui::{Key, Modifiers, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{click_at, edit_window, edit_window_on, frame_of, key, shape_ids, type_text};
use crate::ribbon::keytips::{WIDE, alt_tap, element_rect, keys_shown, linux_window, typed};
use crate::support::{Rest, Window, call, click, controlled, elements_named, move_to, run_command};

/// What the window says of the list: `null` while it is closed.
fn list(w: &Window) -> Value {
    w.state().window_state()["undoList"].clone()
}

/// The rows drawn, from the first: each one's name, and whether it is marked.
fn rows(w: &Window) -> Vec<(String, bool)> {
    w.query_all(By::new().role(Role::ListBoxOption))
        .map(|node| {
            let node = node.accesskit_node();
            (node.label().unwrap_or_default(), node.toggled() == Some(Toggled::True))
        })
        .collect()
}

fn names(w: &Window) -> Vec<String> {
    rows(w).into_iter().map(|(name, _)| name).collect()
}

fn marks(w: &Window) -> Vec<bool> {
    rows(w).into_iter().map(|(_, marked)| marked).collect()
}

/// What the live region of the list's foot says.
fn foot(w: &Window) -> String {
    let said: Vec<(Live, String)> = w
        .query_all(By::new().role(Role::Status))
        .filter(|node| node.accesskit_node().author_id() == Some("qat.undo.count"))
        .map(|node| (node.accesskit_node().live(), node.accesskit_node().label().unwrap_or_default()))
        .collect();
    match said.as_slice() {
        [(live, words)] => {
            assert_eq!(*live, Live::Polite, "it waits for what is being said");
            words.clone()
        }
        other => panic!("one live region says the foot: {other:?}"),
    }
}

/// The steps the drawing holds to take back and to put again, newest first in each.
fn history(w: &mut Window) -> (Value, Value) {
    let steps = w.state_mut().execute("edit.history", &json!({})).unwrap();
    (steps["undo"].clone(), steps["redo"].clone())
}

/// A rectangle dropped, moved and given text: the steps, newest first, are Set Text, Move Object and Drop On Page. → the shape's `ID` and where it
/// was dropped.
fn three_steps(w: &mut Window) -> (u32, (f64, f64, f64, f64)) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    let id = shape_ids(w)[0];
    let dropped = frame_of(w, id);
    run_command(w, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": 0.0}));
    run_command(w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    (id, dropped)
}

/// A window on a drawing with `count` steps to take back, the newest named `Step <count>`.
fn many_steps(count: usize) -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    for n in 1..=count {
        session
            .edit(&format!("Step {n}"), |doc| {
                doc.rename_page(1, &format!("P{n}")).map_err(|e| EngineError::Internal { cmd: "test".to_owned(), msg: e.to_string() })
            })
            .unwrap();
    }
    edit_window_on(session, [1280.0, 900.0])
}

/// Presses the arrow beside Undo.
fn press_arrow(w: &mut Window) {
    let at = element_rect(w, "qat.Undo.list").center();
    click(w, at);
    w.rest();
}

/// Brings the pointer onto the row `n`, moving it, as a person does.
fn point_at_row(w: &mut Window, n: usize) {
    let at = element_rect(w, &format!("qat.undo.step.{n}")).center();
    move_to(w, at - vec2(3.0, 0.0));
    move_to(w, at);
    w.rest();
}

/// Whether the row `n` lies in the part of the list that is shown: under the arrow and above the foot.
fn in_view(w: &Window, n: usize) -> bool {
    let row = element_rect(w, &format!("qat.undo.step.{n}"));
    let arrow = element_rect(w, "qat.Undo.list");
    let count = element_rect(w, "qat.undo.count");
    row.top() >= arrow.bottom() && row.bottom() <= count.top() + 0.5
}

/// How many of the rows the list has drawn.
fn drawn_rows(w: &Window) -> usize {
    elements_named(w, "qat.undo.step.").len()
}

fn marked(w: &Window) -> u64 {
    list(w)["marked"].as_u64().unwrap_or_else(|| panic!("the list is closed: {}", list(w)))
}

// ----: by the pointer, by the keys, by the KeyTip -------------------------------------------------------------------------------------------------------------

#[test]
fn a_click_on_a_row_takes_back_it_and_those_above() {
    let mut w = edit_window([1280.0, 900.0]);
    let (id, dropped) = three_steps(&mut w);
    press_arrow(&mut w);
    assert_eq!(names(&w), ["Set Text", "Move Object", "Drop On Page"]);
    assert_eq!(marks(&w), [false, false, false], "opened by a press, none is marked");
    assert_eq!(foot(&w), "Undo");
    assert_eq!(list(&w), json!({"marked": 0, "rows": 3}));
    point_at_row(&mut w, 2);
    assert_eq!(marks(&w), [true, true, false], "the row under the pointer and every row above it");
    assert_eq!(foot(&w), "Undo 2 Actions");
    point_at_row(&mut w, 1);
    assert_eq!(foot(&w), "Undo 1 Action");
    point_at_row(&mut w, 3);
    assert_eq!(foot(&w), "Undo 3 Actions");
    let second = element_rect(&w, "qat.undo.step.2").center();
    click(&mut w, second);
    w.rest();
    assert_eq!(list(&w), Value::Null, "the list closes");
    assert!(w.state().element("qat.undo.count").is_none(), "and is not drawn");
    assert_eq!(history(&mut w), (json!(["Drop On Page"]), json!(["Move Object", "Set Text"])));
    assert_eq!(frame_of(&w, id), dropped, "the rectangle lies where it was dropped");
    w.get_by_role_and_label(Role::Button, "Redo Move Object");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn down_marks_the_next_row_and_enter_takes_the_marked_steps_back() {
    let mut w = edit_window([1280.0, 900.0]);
    let (id, dropped) = three_steps(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    press_arrow(&mut w);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(marked(&w), 0, "Enter takes nothing back while none is marked, and the list stays");
    let revision = w.state().session().revision();
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(marked(&w), 1);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(marked(&w), 2);
    assert_eq!(foot(&w), "Undo 2 Actions");
    assert_eq!(w.state().session().revision(), revision, "the keys are the list's, not the selected shape's");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(list(&w), Value::Null);
    assert_eq!(history(&mut w), (json!(["Drop On Page"]), json!(["Move Object", "Set Text"])));
    assert_eq!(frame_of(&w, id), dropped);
}

#[test]
fn key_tip_2_opens_the_list_with_the_first_row_marked() {
    let mut w = linux_window(WIDE);
    let (id, dropped) = three_steps(&mut w);
    alt_tap(&mut w);
    typed(&mut w, Key::Num2, "2");
    assert!(keys_shown(&w).is_empty(), "the boxes close: {:?}", keys_shown(&w));
    assert_eq!(list(&w), json!({"marked": 1, "rows": 3}));
    assert_eq!(foot(&w), "Undo 1 Action");
    assert_eq!(history(&mut w).0, json!(["Set Text", "Move Object", "Drop On Page"]), "opening takes nothing back");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(foot(&w), "Undo 2 Actions");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(list(&w), Value::Null);
    assert_eq!(history(&mut w), (json!(["Drop On Page"]), json!(["Move Object", "Set Text"])));
    assert_eq!(frame_of(&w, id), dropped);
}

// ---- the arrow ----------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_arrow_is_greyed_until_there_is_a_step_and_undo_beside_it_still_takes_one() {
    let mut w = edit_window([1280.0, 900.0]);
    let arrow = w.state().element("qat.Undo.list").expect("the arrow is drawn").clone();
    assert!(!arrow.enabled, "nothing to undo");
    w.get_by_role_and_label(Role::Button, "Undo several steps");
    press_arrow(&mut w);
    assert_eq!(list(&w), Value::Null, "a greyed arrow opens nothing");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    assert!(w.state().element("qat.Undo.list").unwrap().enabled, "live after one edit");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 5.0}));
    let undo = element_rect(&w, "qat.Undo").center();
    click(&mut w, undo);
    w.rest();
    assert_eq!(history(&mut w), (json!(["Drop On Page"]), json!(["Drop On Page"])), "the button takes one step");
    assert_eq!(list(&w), Value::Null);
    let (arrow, undo) = (element_rect(&w, "qat.Undo.list"), element_rect(&w, "qat.Undo"));
    assert_eq!(arrow.left(), undo.right() + 1.0, "beside Undo");
    assert_eq!((arrow.width(), arrow.height()), (14.0, undo.height()));
}

// ---- the keys that move the mark ------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_keys_move_the_mark_and_the_list_scrolls_to_it() {
    let mut w = many_steps(40);
    press_arrow(&mut w);
    assert_eq!(list(&w), json!({"marked": 0, "rows": 40}));
    assert_eq!(names(&w)[0], "Step 40", "newest first");
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(marked(&w), 40);
    assert!(in_view(&w, 40), "the last row is in view");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(marked(&w), 40, "Down past the last row stays");
    key(&mut w, Key::Home, Modifiers::NONE);
    assert_eq!(marked(&w), 1);
    assert!(in_view(&w, 1), "the first row is in view");
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(marked(&w), 1, "Up past the first row stays");
    key(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(marked(&w), 13, "a page of twelve rows");
    assert!(in_view(&w, 13));
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(marked(&w), 14);
    assert!(in_view(&w, 14), "the list scrolls to the marked row");
    key(&mut w, Key::PageUp, Modifiers::NONE);
    assert_eq!(marked(&w), 2);
    assert!(in_view(&w, 2));
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(foot(&w), "Undo 40 Actions");
    key(&mut w, Key::Enter, Modifiers::NONE);
    let (undo, redo) = history(&mut w);
    assert_eq!(undo, json!([]), "all forty steps are taken back");
    assert_eq!(redo.as_array().unwrap().len(), 40);
}

#[test]
fn a_thousand_steps_draw_no_more_rows_than_are_in_view() {
    let mut w = many_steps(1000);
    press_arrow(&mut w);
    assert_eq!(list(&w)["rows"], 1000);
    assert!((12..=16).contains(&drawn_rows(&w)), "{}", drawn_rows(&w));
    key(&mut w, Key::End, Modifiers::NONE);
    assert!((12..=16).contains(&drawn_rows(&w)), "{}", drawn_rows(&w));
    assert!(in_view(&w, 1000));
}

// ---- closing ---------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn escape_a_press_elsewhere_and_a_second_press_of_the_arrow_close_it() {
    let mut w = edit_window([1280.0, 900.0]);
    three_steps(&mut w);
    let (before, revision) = (history(&mut w), w.state().session().revision());
    press_arrow(&mut w);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(list(&w), Value::Null, "Escape");
    press_arrow(&mut w);
    assert_eq!(marked(&w), 0, "a list opens with none marked, whatever the last one had");
    click_at(&mut w, 8.0, 3.0);
    assert_eq!(list(&w), Value::Null, "a press on the page");
    press_arrow(&mut w);
    press_arrow(&mut w);
    assert_eq!(list(&w), Value::Null, "the arrow again");
    assert_eq!((history(&mut w), w.state().session().revision()), (before, revision), "nothing was taken back");
}

#[test]
fn another_drawing_closes_it() {
    let mut w = edit_window([1280.0, 900.0]);
    three_steps(&mut w);
    press_arrow(&mut w);
    assert!(list(&w).is_object());
    run_command(&mut w, "file.new", json!({}));
    assert_eq!(list(&w), Value::Null);
    assert!(rows(&w).is_empty());
}

#[test]
fn an_edit_by_the_control_channel_closes_it() {
    let (mut w, tx) = controlled();
    let run = |w: &mut Window, command: &str, params: Value| {
        call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
        w.rest();
    };
    run(&mut w, "file.new", json!({}));
    run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    press_arrow(&mut w);
    assert_eq!(list(&w), json!({"marked": 0, "rows": 1}));
    run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 5.0}));
    assert_eq!(list(&w), Value::Null);
    assert_eq!(history(&mut w), (json!(["Drop On Page", "Drop On Page"]), json!([])), "nothing was taken back");
}

// ---- what follows an Undo sees the last step ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn text_typed_and_not_sent_is_the_first_row_and_is_taken_back() {
    let mut w = linux_window(WIDE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Hello");
    assert_eq!(history(&mut w).0, json!(["Drop On Page"]), "not sent yet");
    alt_tap(&mut w);
    typed(&mut w, Key::Num2, "2");
    assert_eq!(names(&w), ["Set Text", "Drop On Page"], "the KeyTip presses nothing, so the list sends the text itself");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(history(&mut w), (json!(["Drop On Page"]), json!(["Set Text"])));
}

#[test]
fn taking_back_a_delete_two_steps_down_selects_its_shapes_again() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 5.0}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 5.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 7.0}));
    press_arrow(&mut w);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shape_ids(&w), ids);
    assert_eq!(w.state().window_state()["selection"], json!(ids), "the deleted shapes are selected again");
}

/// A window with one rectangle.
fn one_rectangle() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 5.0}));
    let id = shape_ids(&w)[0];
    (w, id)
}

/// Opens the text editor of the shape `id` and duplicates the shape, which closes the editor.
fn duplicate_from_open_text(w: &mut Window, id: u32) {
    run_command(w, "edit.select", json!({"ids": [id]}));
    key(w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().window_state()["editingText"], true);
    run_command(w, "shape.duplicate", json!({"ids": [id], "page": 1, "dx": 1.0, "dy": 0.0}));
    assert_eq!(w.state().window_state()["editingText"], false);
}

/// Opens the list and takes back the newest two steps by the keys.
fn take_back_two(w: &mut Window) {
    press_arrow(w);
    key(w, Key::ArrowDown, Modifiers::NONE);
    key(w, Key::ArrowDown, Modifiers::NONE);
    key(w, Key::Enter, Modifiers::NONE);
}

#[test]
fn one_row_taken_back_opens_the_editor_that_its_step_closed_as_undo_does() {
    let (mut w, id) = one_rectangle();
    duplicate_from_open_text(&mut w, id);
    press_arrow(&mut w);
    point_at_row(&mut w, 1);
    let first = element_rect(&w, "qat.undo.step.1").center();
    click(&mut w, first);
    w.rest();
    assert_eq!(shape_ids(&w), [id]);
    assert_eq!(w.state().window_state()["editingText"], true);
}

#[test]
fn several_rows_taken_back_open_no_editor() {
    // A Duplicate from an open editor, then a move: both are taken back.
    let (mut w, id) = one_rectangle();
    duplicate_from_open_text(&mut w, id);
    let copy = shape_ids(&w)[1];
    run_command(&mut w, "shape.move", json!({"ids": [copy], "dx": 1.0, "dy": 0.0}));
    take_back_two(&mut w);
    assert_eq!(shape_ids(&w), [id], "the copy and its move are taken back");
    assert_eq!(w.state().window_state()["editingText"], false);
    // A move, then the Duplicate: the last step taken closed no editor, whatever the first one closed.
    let (mut w, id) = one_rectangle();
    run_command(&mut w, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": 0.0}));
    duplicate_from_open_text(&mut w, id);
    take_back_two(&mut w);
    assert_eq!(shape_ids(&w), [id]);
    assert_eq!(w.state().window_state()["editingText"], false);
}

// ---- the window command ------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_program_opens_marks_and_closes_the_list() {
    let mut w = edit_window([1280.0, 900.0]);
    assert!(w.state_mut().execute("window.undoList", &json!({})).is_err(), "nothing to undo, nothing to open");
    assert!(w.state_mut().execute("window.undoList", &json!({"open": false})).is_ok(), "closing what is closed is no fault");
    three_steps(&mut w);
    run_command(&mut w, "window.undoList", json!({"mark": 2}));
    assert_eq!(list(&w), json!({"marked": 2, "rows": 3}));
    assert_eq!(foot(&w), "Undo 2 Actions");
    let refused = w.state_mut().execute("window.undoList", &json!({"mark": 4})).unwrap_err().to_string();
    assert!(refused.contains('3') && refused.contains('4'), "{refused}");
    w.rest();
    assert_eq!(list(&w), json!({"marked": 2, "rows": 3}), "a refused mark changes nothing");
    run_command(&mut w, "window.undoList", json!({"open": false}));
    assert_eq!(list(&w), Value::Null);
}

// ---- a small window ------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_arrow_and_the_list_stay_inside_a_small_window() {
    for size in [[480.0, 900.0], [1280.0, 300.0]] {
        let mut w = edit_window(size);
        for x in [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 3.5, 4.5, 5.5, 6.5, 2.5, 7.5, 3.2, 4.2] {
            run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0}));
        }
        press_arrow(&mut w);
        let arrow = element_rect(&w, "qat.Undo.list");
        assert!(arrow.left() >= 0.0 && arrow.right() <= size[0], "{size:?}: {arrow:?}");
        let count = element_rect(&w, "qat.undo.count");
        assert!(count.bottom() <= size[1], "{size:?}: the foot is in the window: {count:?}");
        assert!(count.left() >= 0.0 && count.right() <= size[0], "{size:?}: {count:?}");
        for (name, row, _) in elements_named(&w, "qat.undo.step.") {
            assert!(row.left() >= 0.0 && row.right() <= size[0], "{size:?}: {name} {row:?}");
        }
        assert!(drawn_rows(&w) >= 1, "{size:?}: a row is shown");
    }
}
