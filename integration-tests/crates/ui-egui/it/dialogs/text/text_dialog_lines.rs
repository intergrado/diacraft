//! The Text dialog's Underline and Strikethrough lists: (none), Single and Double, blank where the
//! text differs, each writing the cells of its kind.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::text_dialog::{click_on, held_number, ok_is_one_step, open, revision, undo, window_with_text};
use crate::dialogs::enter_key::focus_on;
use crate::edit::text::editing::{drag_tile_to, key, shape_ids};
use crate::panes::panes::{range_look, select_chars};
use crate::support::{Rest, TempDir, Window, run_command};

fn page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// What the list with this accessible name shows: empty when the text differs.
fn list_shows(w: &Window, label: &str) -> String {
    w.get_by_role_and_label(Role::ComboBox, label).value().unwrap_or_default()
}

/// Opens the list `name` and chooses its item `word`.
fn choose(w: &mut Window, name: &str, word: &str) {
    click_on(w, name);
    click_on(w, &format!("{name}.item.{word}"));
}

/// The value of the `Character` cell `name` of the shape's first run, 0 when the shape holds none.
fn cell(w: &Window, id: u32, name: &str) -> f64 {
    held_number(w, id, Some("Character"), 0, name).unwrap_or(0.0)
}

/// The four cells of the two lines: the style bits, the double underline, the strikethrough and the double one.
fn line_cells(w: &Window, id: u32) -> [f64; 4] {
    ["Style", "DblUnderline", "Strikethru", "DoubleStrikethrough"].map(|name| cell(w, id, name))
}

/// The first half: one shape underlined twice and one not at all, both selected.
#[test]
fn v11_the_list_is_blank_where_the_shapes_differ_and_double_is_one_step() {
    let (mut w, first) = window_with_text();
    drag_tile_to(&mut w, "Rectangle", 6.5, 5.0);
    let second = *shape_ids(&w).iter().find(|id| **id != first).unwrap();
    run_command(&mut w, "shape.set_text", json!({"id": second, "text": "World"}));
    let page = page(&w);
    run_command(&mut w, "text.format", json!({"ids": [first], "page": page, "double_underline": true}));
    run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
    w.rest();
    open(&mut w, "Font");
    assert_eq!(list_shows(&w, "Underline"), "", "the shapes differ");
    assert_eq!(list_shows(&w, "Strikethrough"), "(none)", "neither is struck through");
    let before = revision(&w);
    click_on(&mut w, "textdialog.ok");
    assert_eq!(revision(&w), before, "OK with nothing changed writes nothing");
    open(&mut w, "Font");
    choose(&mut w, "textdialog.underline", "double");
    ok_is_one_step(&mut w);
    for id in [first, second] {
        assert_eq!((cell(&w, id, "DblUnderline"), cell(&w, id, "Style")), (1.0, 0.0), "shape {id}");
    }
    undo(&mut w);
    assert_eq!((cell(&w, first, "DblUnderline"), cell(&w, second, "DblUnderline")), (1.0, 0.0), "one undo step takes both back");
}

/// Each choice writes its own cells and takes the other kind away; (none) on a double line writes none.
#[test]
fn the_three_choices_write_the_cells_of_their_kind() {
    let (mut w, id) = window_with_text();
    for (word, shown, want) in
        [("single", "Single", [4.0, 0.0, 0.0, 0.0]), ("double", "Double", [0.0, 1.0, 0.0, 0.0]), ("none", "(none)", [0.0, 0.0, 0.0, 0.0])]
    {
        open(&mut w, "Font");
        choose(&mut w, "textdialog.underline", word);
        assert_eq!(list_shows(&w, "Underline"), shown);
        ok_is_one_step(&mut w);
        assert_eq!(line_cells(&w, id), want, "Underline {shown}");
    }
    for (word, shown, want) in
        [("single", "Single", [0.0, 0.0, 1.0, 0.0]), ("double", "Double", [0.0, 0.0, 0.0, 1.0]), ("none", "(none)", [0.0, 0.0, 0.0, 0.0])]
    {
        open(&mut w, "Font");
        choose(&mut w, "textdialog.strike", word);
        assert_eq!(list_shows(&w, "Strikethrough"), shown);
        ok_is_one_step(&mut w);
        assert_eq!(line_cells(&w, id), want, "Strikethrough {shown}");
    }
}

/// F11 opens the dialog, Enter opens the list and picks its entry, and Enter on OK applies it: no pointer is needed.
#[test]
fn the_underline_list_is_worked_by_the_keyboard_alone() {
    let (mut w, id) = window_with_text();
    key(&mut w, Key::F11, Modifiers::NONE);
    w.rest();
    w.get_by_role_and_label(Role::ComboBox, "Underline").focus();
    w.rest();
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(egui::Popup::is_any_open(&w.ctx), "Enter opens the list");
    focus_on(&mut w, "textdialog.underline.item.double", "Double");
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert_eq!(list_shows(&w, "Underline"), "Double");
    focus_on(&mut w, "textdialog.ok", "OK");
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert_eq!((cell(&w, id, "DblUnderline"), cell(&w, id, "Style")), (1.0, 0.0));
}

/// With characters selected in the open box the list formats those characters alone, and shows their line.
#[test]
fn the_list_formats_the_characters_selected_in_the_open_box() {
    let dir = TempDir::new("dialog-lines-range");
    let (mut w, _) = crate::edit::text::text_edit::labelled_window(&dir, |app| app);
    select_chars(&mut w, 2, 4);
    key(&mut w, Key::F11, Modifiers::NONE);
    w.rest();
    assert_eq!(list_shows(&w, "Underline"), "(none)");
    choose(&mut w, "textdialog.underline", "double");
    click_on(&mut w, "textdialog.ok");
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the box stays open");
    assert_eq!(w.state().edited_text_selection(), Some((2, 4)), "with the same characters selected");
    assert_eq!(range_look(&mut w, 2, 4)["double_underline"], json!(true));
    assert_eq!(range_look(&mut w, 0, 2)["double_underline"], json!(false), "the others are not");
    key(&mut w, Key::F11, Modifiers::NONE);
    w.rest();
    assert_eq!(list_shows(&w, "Underline"), "Double", "the characters selected have a double line");
    click_on(&mut w, "textdialog.cancel");
}
