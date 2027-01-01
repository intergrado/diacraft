//! Import Rules From another open drawing: one row for each other drawing that holds rule sets, between the shipped sets and From a Drawing...,
//! and a press that takes its sets as it stands now, with its changes that are not saved.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::work;
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key};
use crate::panes::check_diagram::unread_rules_package;
use crate::ribbon::keytips::{WIDE, alt_tap, element_rect, linux_window, typed};
use crate::support::{Rest, TempDir, Window, elements_named, press, run_command};

/// The caption under Check Diagram that opens its menu, and the row of that menu that lists where rules come from.
const CHECK_MENU: &str = "ribbon.Process.DiagramCheckMenu.menu";
const IMPORT: &str = "menu.RulesImportFrom";

/// The prefix of the rows of the other open drawings.
const ROWS: &str = "menu.RulesImportFrom.drawing.";

/// A new drawing with the shipped rule sets `from` imported and not saved.
fn drawing_with(from: &[&str]) -> Session {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({})).unwrap();
    for set in from {
        session.execute("process.import_rules", &json!({ "from": set })).unwrap();
    }
    session
}

fn exec(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

fn refusal(w: &mut Window, from: &str) -> String {
    let error = w.state_mut().execute("process.import_rules", &json!({ "from": from })).unwrap_err().to_string();
    w.rest();
    error
}

fn open_beside(w: &mut Window, session: Session) {
    w.state_mut().open_beside(session).unwrap();
    w.rest();
}

/// Shows the first window of the first drawing, on the Process tab.
fn show_the_first(w: &mut Window) {
    run_command(w, "window.showView", json!({"view": 1}));
    run_command(w, "window.tab", json!({"tab": "Process"}));
}

/// A window on a new drawing with no rule set, with the sessions of `beside` in the drawings behind it.
fn window_beside(beside: Vec<Session>) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    for session in beside {
        open_beside(&mut w, session);
    }
    show_the_first(&mut w);
    w
}

fn set_names(w: &mut Window) -> Vec<String> {
    let sets = exec(w, "process.rule_sets", json!({}));
    sets["rule_sets"].as_array().unwrap().iter().filter_map(|set| set["name"].as_str()).map(str::to_owned).collect()
}

fn undo_steps(w: &Window, drawing: u64) -> usize {
    w.state().session_numbered(drawing).unwrap().history().unwrap().undo_len()
}

fn row_names(w: &Window) -> Vec<String> {
    elements_named(w, ROWS).into_iter().map(|(name, ..)| name).collect()
}

/// Opens the menu under Check Diagram, and then the list of Import Rules From.
fn open_menu(w: &mut Window) {
    press(w, CHECK_MENU);
    w.rest();
    press(w, IMPORT);
    w.rest();
}

/// Closes the list and the menu.
fn close_menu(w: &mut Window) {
    for _ in 0..3 {
        key(w, Key::Escape, Modifiers::NONE);
    }
}

fn top(w: &Window, name: &str) -> f32 {
    element_rect(w, name).top()
}

/// Whether the row drawn as `name` says `label` to a screen reader.
fn says(w: &Window, name: &str, label: &str) -> bool {
    let row = element_rect(w, name);
    w.query_all_by_label(label).any(|node| node.rect().intersects(row.shrink(2.0)))
}

#[test]
fn each_other_drawing_with_rule_sets_has_a_row_and_a_press_takes_them_as_they_stand() {
    let mut w = window_beside(vec![drawing_with(&["flowchart", "diacraft"]), drawing_with(&[])]);
    let (own, theirs) = (undo_steps(&w, 1), undo_steps(&w, 2));
    open_menu(&mut w);
    assert_eq!(
        row_names(&w),
        [format!("{ROWS}2")],
        "one row for the drawing that holds rule sets, none for the empty one and none for the one in front"
    );
    let row = format!("{ROWS}2");
    assert!(says(&w, &row, "Drawing2"), "with the name its tab shows");
    assert!(
        top(&w, "menu.RulesImportFrom.diacraft") < top(&w, &row) && top(&w, &row) < top(&w, "menu.RulesImportFrom.drawing"),
        "between the shipped sets and From a Drawing..."
    );
    press(&mut w, &row);
    w.rest();
    assert_eq!(set_names(&mut w), ["Flowchart", "DiaCraft Rule Set"], "both sets, though the other drawing is not saved");
    assert_eq!(w.state().notice(), Some("Imported 2 rule sets from Drawing2."));
    assert!(row_names(&w).is_empty(), "the menu is closed after the choice");
    assert_eq!(undo_steps(&w, 1), own + 1, "one step");
    assert_eq!(undo_steps(&w, 2), theirs, "none in the other");
    assert!(w.state().session_numbered(2).unwrap().drawing_is_dirty(), "as unsaved as before");
    assert_eq!(w.state().window_state()["drawings"]["active"], json!(1), "it does not come to the front");
    exec(&mut w, "edit.undo", json!({}));
    assert!(set_names(&mut w).is_empty(), "one Undo takes both out");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_set_of_the_same_universal_name_is_replaced_by_the_others() {
    let mut w = window_beside(vec![drawing_with(&["flowchart"])]);
    let made = exec(&mut w, "process.import_rules", json!({"from": "flowchart"}));
    let id = made["imported"][0]["id"].as_u64().unwrap();
    exec(&mut w, "process.rule_set_enable", json!({"rule_set": id, "enabled": false}));
    open_menu(&mut w);
    press(&mut w, &format!("{ROWS}2"));
    w.rest();
    let sets = exec(&mut w, "process.rule_sets", json!({}));
    let list = sets["rule_sets"].as_array().unwrap();
    assert_eq!(list.len(), 1, "one set, not two");
    assert_eq!(list[0]["enabled"], json!(true), "the one of the other drawing");
    assert_eq!(list[0]["id"].as_u64(), Some(id), "in the place of the one there was");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drawing_with_only_hidden_sets_or_rules_that_cannot_be_read_has_no_row() {
    let mut hidden = drawing_with(&["flowchart"]);
    hidden
        .edit("Hide", |doc| {
            let validation = Arc::make_mut(&mut doc.validation);
            validation.rule_sets.iter_mut().for_each(|set| Arc::make_mut(set).hidden = Some(true));
            Ok(())
        })
        .unwrap();
    let dir = TempDir::new("rules-beside-unread");
    let path = dir.file("unread.vsdx");
    std::fs::write(&path, unread_rules_package()).unwrap();
    let mut unread = Session::isolated();
    unread.execute("file.open", &json!({ "path": path })).unwrap();
    unread.execute("process.import_rules", &json!({"from": "flowchart"})).unwrap();
    let mut w = window_beside(vec![hidden, unread]);
    open_menu(&mut w);
    assert!(row_names(&w).is_empty(), "{:?}", row_names(&w));
    assert!(w.state().element("menu.RulesImportFrom.drawing").is_some(), "From a Drawing... stays");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_row_goes_when_that_tab_closes() {
    let mut w = window_beside(vec![drawing_with(&["flowchart"]), drawing_with(&["diacraft"])]);
    open_menu(&mut w);
    assert_eq!(row_names(&w), [format!("{ROWS}2"), format!("{ROWS}3")], "in the order of the row of tabs");
    close_menu(&mut w);
    run_command(&mut w, "window.closeDrawing", json!({"drawing": 2, "discard": true}));
    open_menu(&mut w);
    assert_eq!(row_names(&w), [format!("{ROWS}3")]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_change_of_a_drawing_is_in_the_next_list_and_an_unchanged_one_is_listed_once() {
    let mut w = window_beside(vec![drawing_with(&["flowchart"])]);
    work::reset();
    for _ in 0..100 {
        open_menu(&mut w);
        close_menu(&mut w);
    }
    assert_eq!(work::work().drawing_rules_read, 1, "a hundred openings read the sets once");
    let sets = w.state_mut().execute_behind(2, "process.rule_sets", &json!({})).unwrap();
    let id = sets["rule_sets"][0]["id"].clone();
    w.state_mut().execute_behind(2, "process.rule_set_enable", &json!({"rule_set": id, "enabled": false})).unwrap();
    open_menu(&mut w);
    assert_eq!(work::work().drawing_rules_read, 2, "a change of a drawing is read once more");
    assert_eq!(row_names(&w), [format!("{ROWS}2")], "a set that is off is still offered");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_rows_are_reached_and_pressed_by_keys_alone() {
    let mut w = linux_window(WIDE);
    open_beside(&mut w, drawing_with(&["flowchart"]));
    run_command(&mut w, "window.showView", json!({"view": 1}));
    alt_tap(&mut w);
    typed(&mut w, Key::P, "p");
    typed(&mut w, Key::D, "d");
    typed(&mut w, Key::M, "m");
    let row = format!("{ROWS}2");
    let wanted = element_rect(&w, &row);
    let focused = |w: &Window| -> Option<Rect> { w.ctx.memory(|m| m.focused()).and_then(|id| w.ctx.read_response(id)).map(|r| r.rect) };
    for _ in 0..10 {
        if focused(&w) == Some(wanted) {
            break;
        }
        typed(&mut w, Key::ArrowDown, "");
    }
    assert_eq!(focused(&w), Some(wanted), "the arrows reach the row");
    typed(&mut w, Key::Enter, "");
    assert_eq!(set_names(&mut w), ["Flowchart"], "Enter takes the sets");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_program_names_an_open_drawing_by_its_number() {
    let mut w = window_beside(vec![drawing_with(&["flowchart", "diacraft"]), landscape_session()]);
    let own = undo_steps(&w, 1);
    let answer = exec(&mut w, "process.import_rules", json!({"from": "drawing:2"}));
    assert_eq!(answer["imported"].as_array().map(Vec::len), Some(2), "{answer}");
    assert_eq!(undo_steps(&w, 1), own + 1);
    assert_eq!(set_names(&mut w), ["Flowchart", "DiaCraft Rule Set"]);
    let none = refusal(&mut w, "drawing:3");
    assert!(none.contains("that drawing holds no rule set"), "{none}");
    let closed = refusal(&mut w, "drawing:9");
    assert!(closed.contains("No drawing 9 is open"), "{closed}");
    let front = refusal(&mut w, "drawing:1");
    assert!(front.contains("the drawing that takes the rules"), "{front}");
    let words = refusal(&mut w, "drawing:x");
    assert!(words.contains("drawing:<id>"), "{words}");
    assert_eq!(undo_steps(&w, 1), own + 1, "a refusal makes no step");
    assert_eq!(w.state().ui_panics(), 0);
}
