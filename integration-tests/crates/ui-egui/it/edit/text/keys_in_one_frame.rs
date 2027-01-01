//! Letters typed in the same frame as the key or the press that ends a text box, as a slow frame collects them: each goes where it would go if each key came in a frame of its own.
//! The table of `table_cells` is typed in; its cells in the order Tab goes are `m`, `c`, `d`, `e`, `f`. Two fields of the window that Tab or Enter leave do the same.

use std::path::Path;

use diacraft_engine::Session;
use diacraft_engine::draw::table_cells;
use diacraft_testkit::build::ShapeBuilder;
use diacraft_ui_egui::edit::plain_text;
use egui::{Event, ImeEvent, Key, Modifiers, PointerButton, ViewportEvent, ViewportId};
use serde_json::{Value, json};

use super::editing::{at, edit_window, key, type_text};
use super::table_cells::{double_click, drawing, open, place, words_of};
use crate::files::saving::ctrl;
use crate::sheet::sheet_window::{one_page, open_shape, right_click, sheet, window_on};
use crate::support::{Rest, TempDir, Window, controlled_with, press as press_element, run_command, send};

/// The events arrive at once, in the frame the window draws next; the frames that follow are drawn while any wait.
fn in_one_frame(w: &mut Window, events: Vec<Event>) {
    w.input_mut().events.extend(events);
    w.step();
    for _ in 0..40 {
        if w.state().pending_input() == 0 {
            break;
        }
        w.step();
    }
    w.rest();
}

fn press(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

fn tab() -> Event {
    press(Key::Tab, Modifiers::NONE)
}

fn letters(text: &str) -> Event {
    Event::Text(text.to_owned())
}

/// A letter as a keyboard gives it: the press of its key, then the character.
fn typed(key: Key, character: &str) -> [Event; 2] {
    [press(key, Modifiers::NONE), letters(character)]
}

fn all_words(w: &Window, cells: &[u32]) -> Vec<String> {
    cells.iter().map(|id| words_of(w, *id)).collect()
}

/// A table with the box open on its first cell and "a" typed in it, which replaces what the cell held.
fn typing_in_the_first_cell() -> (Window, Vec<u32>, TempDir) {
    let (mut w, _, cells, dir) = open();
    double_click(&mut w, place(0, 0));
    type_text(&mut w, "a");
    (w, cells, dir)
}

fn end_typing(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
}

/// The words of the cells of the first table of the file at `path`.
fn words_in_file(path: &Path) -> Vec<String> {
    let mut session = Session::new();
    session.execute("file.open", &json!({ "path": path })).unwrap();
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let table = page.shapes.iter().next().expect("the table").id;
    table_cells(doc, page.id, table).into_iter().map(|id| plain_text(doc, page.id, id)).collect()
}

#[test]
fn a_letter_typed_in_the_frame_of_tab_is_kept() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![letters("b"), tab()]);
    end_typing(&mut w);
    assert_eq!(all_words(&w, &cells), ["ab", "c", "d", "e", "f"]);
}

#[test]
fn a_letter_typed_after_tab_in_its_frame_goes_to_the_next_cell() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![tab(), letters("b")]);
    end_typing(&mut w);
    assert_eq!(all_words(&w, &cells), ["a", "b", "d", "e", "f"]);
}

#[test]
fn a_letter_typed_in_the_frame_of_escape_is_kept() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![letters("b"), press(Key::Escape, Modifiers::NONE)]);
    assert_eq!(all_words(&w, &cells), ["ab", "c", "d", "e", "f"]);
}

#[test]
fn each_key_in_a_frame_of_its_own_is_kept() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![letters("b")]);
    in_one_frame(&mut w, vec![tab()]);
    in_one_frame(&mut w, vec![letters("x")]);
    end_typing(&mut w);
    assert_eq!(all_words(&w, &cells), ["ab", "x", "d", "e", "f"]);
}

#[test]
fn a_letter_typed_in_the_frame_of_ctrl_enter_is_kept() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![letters("b"), press(Key::Enter, ctrl())]);
    assert_eq!(w.state().edited_text_shape(), None);
    assert_eq!(all_words(&w, &cells), ["ab", "c", "d", "e", "f"]);
}

#[test]
fn a_letter_typed_in_the_frame_of_an_enter_that_ends_the_text_is_kept() {
    let (mut w, _, cells, _dir) = open();
    run_command(&mut w, "window.enterEndsText", json!({"on": true}));
    double_click(&mut w, place(0, 0));
    type_text(&mut w, "a");
    in_one_frame(&mut w, vec![letters("b"), press(Key::Enter, Modifiers::NONE)]);
    assert_eq!(w.state().edited_text_shape(), None);
    assert_eq!(all_words(&w, &cells), ["ab", "c", "d", "e", "f"]);
}

#[test]
fn letters_on_both_sides_of_shift_tab_go_to_their_cells() {
    let (mut w, _, cells, _dir) = open();
    double_click(&mut w, place(0, 2));
    type_text(&mut w, "x");
    in_one_frame(&mut w, vec![letters("y"), press(Key::Tab, Modifiers::SHIFT), letters("z")]);
    assert_eq!(w.state().edited_text_shape(), Some(cells[0]));
    end_typing(&mut w);
    assert_eq!(all_words(&w, &cells), ["z", "xy", "d", "e", "f"]);
}

#[test]
fn letters_between_two_tabs_of_one_frame_go_to_their_cells() {
    let (mut w, _, cells, _dir) = open();
    double_click(&mut w, place(0, 0));
    let mut keys = Vec::new();
    keys.extend(typed(Key::Num1, "1"));
    keys.extend(typed(Key::Num2, "2"));
    keys.push(tab());
    keys.extend(typed(Key::Num3, "3"));
    keys.extend(typed(Key::Num4, "4"));
    keys.push(tab());
    in_one_frame(&mut w, keys);
    assert_eq!(w.state().edited_text_shape(), Some(cells[2]));
    end_typing(&mut w);
    assert_eq!(all_words(&w, &cells), ["12", "34", "d", "e", "f"]);
}

#[test]
fn two_tabs_in_a_row_in_one_frame_pass_over_a_cell() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![letters("z"), tab(), tab(), letters("b")]);
    end_typing(&mut w);
    assert_eq!(all_words(&w, &cells), ["az", "c", "b", "e", "f"]);
}

#[test]
fn a_letter_typed_in_the_frame_of_a_press_away_from_the_box_is_kept() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    let away = at(&w, 1.0, 1.0);
    let button = |pressed| Event::PointerButton { pos: away, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    in_one_frame(&mut w, vec![letters("b"), Event::PointerMoved(away), button(true), button(false)]);
    assert_eq!(w.state().edited_text_shape(), None);
    assert_eq!(all_words(&w, &cells), ["ab", "c", "d", "e", "f"]);
}

#[test]
fn words_an_input_method_gives_in_the_frame_of_tab_are_kept() {
    let (mut w, _, cells, _dir) = open();
    double_click(&mut w, place(0, 0));
    in_one_frame(&mut w, vec![Event::Ime(ImeEvent::Preedit { text: "に".to_owned(), active_range_chars: None })]);
    in_one_frame(&mut w, vec![Event::Ime(ImeEvent::Commit("日".to_owned())), tab()]);
    end_typing(&mut w);
    assert_eq!(all_words(&w, &cells), ["日", "c", "d", "e", "f"]);
}

#[test]
fn a_saved_drawing_holds_the_letters_of_a_frame() {
    let (mut w, _cells, dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![letters("b"), tab(), letters("x"), press(Key::Escape, Modifiers::NONE)]);
    let odg = dir.file("typed.odg");
    run_command(&mut w, "file.save_as", json!({ "path": odg }));
    assert_eq!(words_in_file(&odg), ["ab", "x", "d", "e", "f"]);
}

#[test]
fn a_letter_typed_in_the_frame_of_ctrl_b_is_kept() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![letters("b"), press(Key::B, ctrl()), letters("c")]);
    end_typing(&mut w);
    assert_eq!(all_words(&w, &cells), ["abc", "c", "d", "e", "f"]);
}

#[test]
fn a_letter_typed_in_the_frame_of_ctrl_s_is_saved() {
    let (mut w, _cells, dir) = typing_in_the_first_cell();
    in_one_frame(&mut w, vec![letters("b"), press(Key::S, ctrl())]);
    assert_eq!(words_in_file(&dir.file("t.fodg")), ["ab", "c", "d", "e", "f"]);
}

#[test]
fn a_close_in_the_frame_of_a_letter_asks_about_it() {
    let (mut w, _, cells, _dir) = open();
    double_click(&mut w, place(0, 0));
    w.input_mut().events.push(letters("b"));
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    for _ in 0..8 {
        w.step();
    }
    assert!(w.state().prompt_open(), "the question about unsaved changes is up");
    assert_eq!(words_of(&w, cells[0]), "b");
}

#[test]
fn a_close_while_letters_wait_asks_about_them() {
    let (mut w, cells, _dir) = typing_in_the_first_cell();
    w.input_mut().events.extend([letters("b"), tab(), letters("x")]);
    w.step();
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    for _ in 0..12 {
        w.step();
    }
    assert!(w.state().prompt_open(), "the question about unsaved changes is up");
    assert_eq!(all_words(&w, &cells), ["ab", "x", "d", "e", "f"]);
}

#[test]
fn letters_the_control_channel_types_around_tab_go_to_their_cells() {
    let dir = TempDir::new("typed-channel");
    let path = dir.path().join("t.fodg");
    std::fs::write(&path, drawing()).unwrap();
    let (mut w, tx) = controlled_with(|mut app| {
        app.execute("file.open", &json!({ "path": path })).unwrap();
        app
    });
    w.rest();
    let cells = super::table_cells::table_of(&w).1;
    double_click(&mut w, place(0, 0));
    // The box opens as the first letter is typed: nothing waits before there is one.
    type_text(&mut w, "a");
    send(&tx, "ui.text", json!({"text": "b"}));
    send(&tx, "ui.key", json!({"key": "tab"}));
    send(&tx, "ui.text", json!({"text": "x"}));
    send(&tx, "ui.key", json!({"key": "escape"}));
    for _ in 0..40 {
        w.step();
    }
    w.rest();
    assert_eq!(all_words(&w, &cells), ["ab", "x", "d", "e", "f"]);
}

#[test]
fn a_letter_typed_in_the_frame_of_tab_is_kept_in_the_name_of_a_page() {
    let mut w = edit_window([1280.0, 900.0]);
    let tab_at = w.state().element("page-tab.1").expect("the page's tab").rect.center();
    right_click(&mut w, tab_at);
    press_element(&mut w, "page-menu.Rename");
    w.rest();
    in_one_frame(&mut w, vec![letters("Plan"), tab()]);
    let pages = &w.state().session().document().unwrap().pages;
    assert_eq!(&*pages.get(0).unwrap().name, "Plan");
}

/// A window with the ShapeSheet of a box open on its Width, and "3" typed, which begins an edit of the cell.
fn typing_in_a_cell_of_the_sheet() -> Window {
    let shape = ShapeBuilder::new(10).cell_u("Width", "2", "IN").cell_u("Height", "1", "IN").cell("PinX", "4").cell("PinY", "4");
    let mut w = window_on(one_page(shape), [1400.0, 900.0]);
    open_shape(&mut w, 10);
    run_command(&mut w, "window.sheetSelect", json!({"cell": "Width"}));
    type_text(&mut w, "3");
    w
}

/// The cells the sheet has sent to be written, each with its formula, in order.
fn written(w: &Window) -> Vec<Value> {
    let journal = w.state().session().journal();
    journal.iter().filter(|(id, _)| id == "sheet.set_cell").map(|(_, params)| json!([params["cell"], params["formula"]])).collect()
}

#[test]
fn a_letter_typed_in_the_frame_of_enter_is_kept_in_a_cell_of_the_sheet() {
    let mut w = typing_in_a_cell_of_the_sheet();
    in_one_frame(&mut w, vec![letters(".5"), press(Key::Enter, Modifiers::NONE), letters("4")]);
    assert_eq!(written(&w), [json!(["Width", "3.5"])]);
    // Enter goes down a cell, and what was typed after it begins an edit of that cell.
    assert_eq!(sheet(&w)["edit"]["text"], json!("4"));
}
