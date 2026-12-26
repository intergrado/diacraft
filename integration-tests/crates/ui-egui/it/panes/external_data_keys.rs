//! The keys of the window while the External Data window's grid, or the Help pane, has the keyboard: the shortcuts that change the drawing wait,
//! and the files, views, tools, undo and redo still run. And the grid's own keys: Tab to it and from it, the arrows and the rest, the row's menu, and
//! what a screen reader hears. The keys are given to egui as a person's would be, and what is checked is what the drawing holds, what is selected and
//! what the window drew.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_engine::Session;
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key as RowKey, MAX_DATA_ROWS, NewDataSet};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, work};
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, Pos2, pos2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, key};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, TempDir, Window, click, drag, fast_window, run_command};

// ---- the drawing and the window ----------------------------------------------------------------------------------------------------------

fn cells(texts: &[&str]) -> Vec<Option<Box<str>>> {
    texts.iter().map(|t| (!t.is_empty()).then(|| Box::from(*t))).collect()
}

/// Parts: the text column Part and the number column Qty, and three rows (ids 1 to 3).
fn parts() -> NewDataSet {
    let column = |name: &str, kind: ColumnType| Column::new(name, format!("_VisDM_{name}")).of_type(kind);
    let columns = vec![column("Part", ColumnType::String), column("Qty", ColumnType::Number)];
    let rows = vec![cells(&["Bolt", "12"]), cells(&["Nut", "40"]), cells(&["Washer", "7"])];
    NewDataSet { name: "Parts".to_owned(), source: None, columns, rows, key: RowKey::RowOrder, time_refreshed: None }
}

/// A drawing with the data set Parts and two rectangles (ids 1 and 2).
fn two_shapes() -> Session {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(parts()).unwrap())).unwrap();
    for x in [2.0, 5.0] {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap();
    }
    s
}

fn app(session: Session) -> DiacraftApp {
    DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer())
}

/// A window on `app` with the External Data window open below the drawing.
fn shown(app: DiacraftApp) -> Window {
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    w
}

fn shown_on(session: Session) -> Window {
    shown(app(session))
}

fn click_on(w: &mut Window, name: &str) {
    let to = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, to);
    w.rest();
}

/// What the keys must leave as it was: the drawing's revision, the steps of Undo and the shapes selected.
fn drawing_of(w: &Window) -> (u64, usize, Vec<u32>) {
    let session = w.state().session();
    (session.revision(), session.history().map_or(0, |h| h.undo_len()), w.state().selection().to_vec())
}

fn selected_rows(w: &Window) -> Value {
    w.state().window_state()["externalData"]["selectedRows"].clone()
}

/// The keys that act on the drawing, each with its modifiers and what it is. Delete and the clipboard keys are in it: they waited before.
fn keys_that_change_the_drawing() -> [(Key, Modifiers, &'static str); 13] {
    [
        (Key::D, ctrl(), "Ctrl+D"),
        (Key::G, ctrl(), "Ctrl+G"),
        (Key::G, ctrl_shift(), "Ctrl+Shift+G"),
        (Key::B, ctrl(), "Ctrl+B"),
        (Key::I, ctrl(), "Ctrl+I"),
        (Key::L, ctrl(), "Ctrl+L"),
        (Key::H, ctrl(), "Ctrl+H"),
        (Key::F, ctrl_shift(), "Ctrl+Shift+F"),
        (Key::F11, Modifiers::SHIFT, "Shift+F11"),
        (Key::K, Modifiers { alt: true, ..ctrl() }, "Ctrl+Alt+K"),
        (Key::F2, Modifiers::NONE, "F2"),
        (Key::ArrowRight, Modifiers::NONE, "Right"),
        (Key::Delete, Modifiers::NONE, "Delete"),
    ]
}

/// Selects both shapes in the drawing, which has the keyboard.
fn select_both_shapes(w: &mut Window) {
    key(w, Key::A, ctrl());
    assert_eq!(w.state().selection().len(), 2, "Ctrl+A selects the shapes while the drawing has the keyboard");
}

/// With the keyboard elsewhere every key of [`keys_that_change_the_drawing`] leaves the drawing as it is.
fn none_of_the_keys_change_the_drawing(w: &mut Window) {
    let before = drawing_of(w);
    for (pressed, modifiers, words) in keys_that_change_the_drawing() {
        key(w, pressed, modifiers);
        assert_eq!(drawing_of(w), before, "{words}");
    }
}

// ---- which keys pass ----------------------------------------------------------------------------------------------------------------------

#[test]
fn ctrl_a_and_the_drawing_keys_leave_the_drawing_alone_while_the_grid_has_the_keyboard() {
    let mut w = shown_on(two_shapes());
    click_on(&mut w, "externaldata.line.1");
    let before = drawing_of(&w);
    assert!(before.2.is_empty(), "nothing is selected in the drawing");
    key(&mut w, Key::A, ctrl());
    assert_eq!(drawing_of(&w), before, "Ctrl+A selects no shape");
    assert_eq!(selected_rows(&w), json!([1, 2, 3]), "it selects all the rows");
}

#[test]
fn the_keys_that_change_the_drawing_wait_while_the_grid_has_the_keyboard() {
    let mut w = shown_on(two_shapes());
    select_both_shapes(&mut w);
    click_on(&mut w, "externaldata.line.1");
    assert_eq!(selected_rows(&w), json!([1]));
    none_of_the_keys_change_the_drawing(&mut w);
}

#[test]
fn undo_redo_and_save_still_run_while_the_grid_has_the_keyboard() {
    let mut w = shown_on(two_shapes());
    click_on(&mut w, "externaldata.line.1");
    let steps = drawing_of(&w).1;
    key(&mut w, Key::Z, ctrl());
    assert_eq!(drawing_of(&w).1, steps - 1, "Ctrl+Z undoes");
    key(&mut w, Key::Y, ctrl());
    assert_eq!(drawing_of(&w).1, steps, "Ctrl+Y redoes");
}

#[test]
fn ctrl_s_still_saves_while_the_grid_has_the_keyboard() {
    let dir = TempDir::new("grid-save");
    let target = dir.file("parts.diacraft");
    let (asked, path) = (Arc::new(AtomicUsize::new(0)), target.clone());
    let count = Arc::clone(&asked);
    let mut w = shown(app(two_shapes()).with_save_picker(Arc::new(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
        Some(path.clone())
    })));
    click_on(&mut w, "externaldata.line.1");
    key(&mut w, Key::S, ctrl());
    w.rest();
    assert_eq!(asked.load(Ordering::SeqCst), 1, "Ctrl+S asked for a file");
    assert!(target.exists(), "and saved the drawing");
}

#[test]
fn escape_gives_ctrl_a_back_to_the_shapes() {
    let mut w = shown_on(two_shapes());
    click_on(&mut w, "externaldata.line.1");
    key(&mut w, Key::Escape, Modifiers::NONE);
    select_both_shapes(&mut w);
}

#[test]
fn the_drawing_keys_wait_while_the_help_pane_has_the_keyboard_and_ctrl_a_stays_the_panes() {
    let mut w = shown_on(two_shapes());
    select_both_shapes(&mut w);
    run_command(&mut w, "window.help", json!({"topic": "use-help"}));
    w.rest();
    click_on(&mut w, "help.title");
    assert_eq!(w.state().window_state()["help"]["keys"], json!(true), "the press gave the pane the keyboard");
    let before = drawing_of(&w);
    key(&mut w, Key::A, ctrl());
    assert_eq!(drawing_of(&w), before, "Ctrl+A selects no shape and changes nothing");
    none_of_the_keys_change_the_drawing(&mut w);
    let steps = drawing_of(&w).1;
    key(&mut w, Key::Z, ctrl());
    assert_eq!(drawing_of(&w).1, steps - 1, "Ctrl+Z undoes from the pane too");
}

// ---- the grid's keys ----------------------------------------------------------------------------------------------------------------------

/// A data set Parts of `count` rows, Part 1 to Part `count`, ids 1 to `count`.
fn many(count: usize) -> NewDataSet {
    let rows = (1..=count).map(|n| cells(&[&format!("Part {n}"), "1"])).collect();
    NewDataSet { rows, ..parts() }
}

fn drawing_with(set: NewDataSet) -> Session {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(set).unwrap())).unwrap();
    s
}

fn state_of(w: &Window) -> Value {
    w.state().window_state()["externalData"].clone()
}

fn focus_row(w: &Window) -> Value {
    state_of(w)["focusRow"].clone()
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// Puts the keyboard on the tab of the data set `name` and presses Tab: the keyboard goes to the grid.
fn tab_into_grid(w: &mut Window, name: &str) {
    w.get_by_role_and_label(Role::Button, name).focus();
    w.rest();
    key(w, Key::Tab, Modifiers::NONE);
}

/// The label of what a screen reader reads: the widget with the focus, or the one it says is current.
fn heard(w: &Window) -> Option<String> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label())
}

fn heard_selected(w: &Window) -> Option<bool> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().is_selected())
}

/// The key pressed, and the one frame it takes: the release is the next frame's.
fn key_in_one_frame(w: &mut Window, pressed: Key, modifiers: Modifiers) {
    w.input_mut().events.push(Event::Key { key: pressed, physical_key: None, pressed: true, repeat: false, modifiers });
    w.step();
}

/// Whether the line of row `row` is whole between the headings and the tabs.
fn in_view(w: &Window, row: u32) -> bool {
    let Some(line) = w.state().element(&format!("externaldata.line.{row}")).map(|e| e.rect) else { return false };
    line.top() >= rect_of(w, "externaldata.heading.0").bottom() - 1.0 && line.bottom() <= rect_of(w, "externaldata.tab.1").top() + 1.0
}

#[test]
fn tab_goes_into_the_grid_and_the_arrows_move_and_extend_the_selection() {
    let mut w = shown_on(drawing_with(many(60)));
    tab_into_grid(&mut w, "Parts");
    assert_eq!(rect_of(&w, "externaldata.current"), rect_of(&w, "externaldata.line.1"), "a ring round the first row");
    assert_eq!(selected_rows(&w), json!([]), "Tab selects nothing");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!((selected_rows(&w), focus_row(&w)), (json!([3]), json!(3)));
    key(&mut w, Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!((selected_rows(&w), focus_row(&w)), (json!([3, 4]), json!(4)), "from the row it began at");
    key(&mut w, Key::ArrowUp, Modifiers::SHIFT);
    key(&mut w, Key::ArrowUp, Modifiers::SHIFT);
    assert_eq!((selected_rows(&w), focus_row(&w)), (json!([2, 3]), json!(2)), "it shrinks and grows past the row it began at");
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(selected_rows(&w), json!([60]));
    assert!(in_view(&w, 60), "the last row is on view");
    key(&mut w, Key::Home, Modifiers::SHIFT);
    assert_eq!(selected_rows(&w).as_array().map(Vec::len), Some(60), "Shift+Home takes the selection along");
    assert!(in_view(&w, 1));
}

#[test]
fn a_screen_reader_hears_a_list_with_its_rows_and_the_current_row_with_its_links() {
    let mut s = two_shapes();
    s.execute("data.link", &json!({"set": 1, "row": 2, "shapes": [1, 2]})).unwrap();
    let mut w = shown_on(s);
    assert!(w.query_by_role_and_label(Role::ListBox, "Parts: 3 rows").is_some(), "the grid is a list with its number of rows");
    tab_into_grid(&mut w, "Parts");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(heard(&w).as_deref(), Some("Nut, 40, Linked to 2 shapes"));
    assert_eq!(heard_selected(&w), Some(true));
    key(&mut w, Key::ArrowDown, Modifiers::COMMAND);
    assert_eq!(heard(&w).as_deref(), Some("Washer, 7"));
    assert_eq!(heard_selected(&w), Some(false), "Ctrl moved the current row and left the selection");
}

#[test]
fn ctrl_moves_the_current_row_and_space_turns_its_selection() {
    let mut w = shown_on(drawing_with(many(10)));
    tab_into_grid(&mut w, "Parts");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::ArrowDown, ctrl());
    key(&mut w, Key::ArrowDown, ctrl());
    assert_eq!((selected_rows(&w), focus_row(&w)), (json!([2]), json!(4)));
    key(&mut w, Key::Space, ctrl());
    assert_eq!(selected_rows(&w), json!([2, 4]), "Space takes the current row in");
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(selected_rows(&w), json!([2]), "and out");
    key(&mut w, Key::A, ctrl());
    assert_eq!(selected_rows(&w).as_array().map(Vec::len), Some(10), "Ctrl+A selects all rows");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(selected_rows(&w).as_array().map(Vec::len), Some(10), "Enter does nothing");
}

#[test]
fn page_up_and_page_down_move_a_screenful() {
    let mut w = shown_on(drawing_with(many(100)));
    tab_into_grid(&mut w, "Parts");
    key(&mut w, Key::PageDown, Modifiers::NONE);
    let to = focus_row(&w).as_u64().unwrap();
    assert!((5..=20).contains(&to), "a screenful of the eight lines or so: {to}");
    assert!(in_view(&w, u32::try_from(to).unwrap()));
    key(&mut w, Key::PageDown, Modifiers::SHIFT);
    assert_eq!(selected_rows(&w).as_array().map(|a| a.len() as u64), Some(to), "with Shift the selection goes along");
    key(&mut w, Key::PageUp, Modifiers::NONE);
    key(&mut w, Key::PageUp, Modifiers::NONE);
    assert_eq!(focus_row(&w), json!(1));
}

#[test]
fn left_and_right_scroll_the_columns() {
    let columns = (1..=8).map(|n| Column::new(format!("C{n}"), format!("_VisDM_C{n}")).of_type(ColumnType::String)).collect();
    let row = cells(&["a", "b", "c", "d", "e", "f", "g", "h"]);
    let mut s = drawing_with(NewDataSet { columns, rows: vec![row], ..parts() });
    for n in 1..=8 {
        s.execute("data.columns", &json!({"set": 1, "column": format!("C{n}"), "width": 300})).unwrap();
    }
    let mut w = shown_on(s);
    tab_into_grid(&mut w, "Parts");
    let at_start = rect_of(&w, "externaldata.heading.1").left();
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    let scrolled = rect_of(&w, "externaldata.heading.1").left();
    assert!(at_start - scrolled > 300.0, "Right brings the second column to the left edge: {at_start} {scrolled}");
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    assert!((rect_of(&w, "externaldata.heading.1").left() - at_start).abs() < 1.0, "Left goes back");
    assert_eq!(selected_rows(&w), json!([]), "they move no row");
}

#[test]
fn tab_and_shift_tab_leave_the_grid_and_give_the_keys_back() {
    let mut w = shown_on(two_shapes());
    tab_into_grid(&mut w, "Parts");
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(heard(&w).as_deref(), Some("Parts"), "back on the tab of the data set");
    assert!(!drawn(&w, "externaldata.current"), "the ring is gone");
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert!(drawn(&w, "externaldata.current"), "and back again");
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert!(!drawn(&w, "externaldata.current"));
    select_both_shapes(&mut w);
}

fn shape_count(w: &Window) -> usize {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.len()
}

#[test]
fn a_row_dropped_on_the_page_gives_the_keyboard_back_to_the_drawing() {
    let mut w = shown_on(two_shapes());
    click_on(&mut w, "externaldata.line.1");
    let from = rect_of(&w, "externaldata.line.1").center();
    let to = at(&w, 8.0, 6.0);
    drag(&mut w, from, to - from);
    w.rest();
    assert_eq!(shape_count(&w), 3, "the row made a shape, which is selected");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(shape_count(&w), 2, "Delete is the drawing's again");
}

// ---- the row's menu -----------------------------------------------------------------------------------------------------------------------

/// The data set of [`two_shapes`] with row 2 linked to shape 1, in a window with the grid holding the keyboard and row 2 current.
fn on_a_linked_row() -> Window {
    let mut s = two_shapes();
    s.execute("data.link", &json!({"set": 1, "row": 2, "shapes": [1]})).unwrap();
    let mut w = shown_on(s);
    click_on(&mut w, "externaldata.line.2");
    w
}

fn menu_is_open(w: &Window) -> bool {
    !state_of(w)["menu"].is_null()
}

#[test]
fn the_menu_key_opens_the_rows_menu_and_enter_runs_an_entry_on_the_row() {
    let mut w = on_a_linked_row();
    let steps = drawing_of(&w).1;
    key(&mut w, Key::Menu, Modifiers::NONE);
    assert!(menu_is_open(&w));
    assert_eq!(heard(&w).as_deref(), Some("Select All"), "the first live entry is chosen");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(heard(&w).as_deref(), Some("Unlink"), "Link to Selected Shapes is greyed and passed over");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!menu_is_open(&w));
    assert_eq!(drawing_of(&w).1, steps + 1, "Unlink ran on the row");
    assert!(w.state().session().document().unwrap().data_sets.get(1).unwrap().shapes_of_row(2).is_empty());
    key(&mut w, Key::A, ctrl());
    assert_eq!(selected_rows(&w), json!([1, 2, 3]), "the grid keeps the keyboard");
}

#[test]
fn shift_f10_opens_the_rows_menu_and_escape_closes_it_and_the_grid_keeps_the_keyboard() {
    let mut w = on_a_linked_row();
    key(&mut w, Key::F10, Modifiers::SHIFT);
    assert!(menu_is_open(&w));
    assert_eq!(heard(&w).as_deref(), Some("Select All"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!menu_is_open(&w));
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(focus_row(&w), json!(3), "the arrows are the grid's again");
    assert!(w.state().selection().is_empty());
}

// ---- hard cases ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_grid_as_full_as_a_data_set_gets_takes_one_frame_for_each_key_and_no_more_work_than_a_press() {
    let last = MAX_DATA_ROWS;
    let mut w = shown_on(drawing_with(many(last)));
    work::reset();
    click_on(&mut w, "externaldata.line.1");
    let press = work::work();
    assert_eq!(press.grid_works, 0, "a press works nothing out");
    for (pressed, modifiers, row) in [
        (Key::ArrowDown, Modifiers::NONE, 2),
        (Key::End, Modifiers::NONE, last),
        (Key::ArrowUp, Modifiers::SHIFT, last - 1),
        (Key::Home, Modifiers::NONE, 1),
    ] {
        work::reset();
        key_in_one_frame(&mut w, pressed, modifiers);
        assert_eq!(focus_row(&w), json!(row), "{pressed:?}");
        assert_eq!(rect_of(&w, "externaldata.current"), rect_of(&w, &format!("externaldata.line.{row}")), "{pressed:?}: drawn in that frame");
        let done = work::work();
        assert_eq!(done.grid_works, 0, "{pressed:?} works nothing out again");
        assert!(done.grid_lines_drawn < 40, "{pressed:?} draws the lines in view alone: {}", done.grid_lines_drawn);
        w.input_mut().events.push(Event::Key { key: pressed, physical_key: None, pressed: false, repeat: false, modifiers });
        w.rest();
    }
    key(&mut w, Key::A, ctrl());
    assert_eq!(selected_rows(&w).as_array().map(Vec::len), Some(last));
}

/// A point of the grid below the headings.
fn blank_of_the_grid(w: &Window) -> Pos2 {
    pos2(rect_of(w, "externaldata.heading.0").center().x, rect_of(w, "externaldata.heading.0").bottom() + 30.0)
}

#[test]
fn an_empty_data_set_takes_every_key_and_nothing_breaks() {
    let mut w = shown_on(drawing_with(NewDataSet { rows: Vec::new(), ..parts() }));
    let at = blank_of_the_grid(&w);
    click(&mut w, at);
    w.rest();
    for (pressed, modifiers) in [
        (Key::ArrowDown, Modifiers::NONE),
        (Key::ArrowUp, Modifiers::SHIFT),
        (Key::Home, Modifiers::NONE),
        (Key::End, ctrl()),
        (Key::PageDown, Modifiers::NONE),
        (Key::ArrowRight, Modifiers::NONE),
        (Key::Space, ctrl()),
        (Key::A, ctrl()),
    ] {
        key(&mut w, pressed, modifiers);
    }
    assert_eq!((selected_rows(&w), focus_row(&w)), (json!([]), Value::Null));
    key(&mut w, Key::F10, Modifiers::SHIFT);
    assert!(menu_is_open(&w), "the menu of the blank space");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_current_row_that_goes_by_a_refresh_leaves_the_nearest_one_current() {
    let dir = TempDir::new("grid-refresh");
    let file = dir.file("costs.csv");
    std::fs::write(&file, "ID,Part\n1,Bolt\n2,Nut\n3,Washer\n").unwrap();
    let mut s = diacraft_testkit::fixtures::landscape_session();
    s.execute("data.import", &json!({"kind": "csv", "path": file.to_str().unwrap(), "key": ["ID"]})).unwrap();
    let mut w = shown_on(s);
    click_on(&mut w, "externaldata.line.3");
    assert_eq!(focus_row(&w), json!(3));
    std::fs::write(&file, "ID,Part\n1,Bolt\n2,Nut\n").unwrap();
    let answer = w.state_mut().execute("data.refresh", &json!({"sets": [1]})).unwrap();
    assert_eq!(answer["results"][0]["status"], json!("completed"), "{answer}");
    w.rest();
    assert_eq!((selected_rows(&w), focus_row(&w)), (json!([]), json!(2)), "the last row that is left is current");
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(selected_rows(&w), json!([1]));
    assert_eq!(w.state().ui_panics(), 0);
}
