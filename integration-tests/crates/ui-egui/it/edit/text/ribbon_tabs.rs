//! **Choosing another ribbon tab while typing in a shape.** A press that only changes what the ribbon shows keeps the open text box, its caret and its selection; File, Comments, Share and the page end the
//! edit.

use diacraft_engine::draw::shown_text_view;
use egui::os::OperatingSystem;
use egui::{Key, Modifiers, pos2};

use crate::edit::text::editing::{click_at, edit_window_on, key, type_text};
use crate::edit::text::two_places::{boxed, close, edit, put_caret};
use crate::ribbon::keytips::{alt_tap, typed};
use crate::support::{Rest, Window, click, press};

/// The text of the box, with its two spaces where a sign or a field goes.
const TEXT: &str = "Page  of the plan";

/// A window of `size` on a drawing with one box that holds `text`, open for typing. → the window and the box.
fn typing(text: &str, size: [f32; 2]) -> (Window, u32) {
    let (session, id) = boxed(text, &[]);
    let mut w = edit_window_on(session, size);
    edit(&mut w, id);
    (w, id)
}

/// The same with a wide window, and `length` characters from `at` on selected.
fn selecting(at: usize, length: usize) -> (Window, u32) {
    let (mut w, id) = typing(TEXT, [1400.0, 900.0]);
    put_caret(&mut w, at);
    for _ in 0..length {
        key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((at, at + length)), "set up");
    (w, id)
}

/// The box of `id` is still open with `selection`.
fn assert_open(w: &Window, id: u32, selection: (usize, usize), what: &str) {
    assert_eq!(w.state().edited_text_shape(), Some(id), "{what}: the box is open");
    assert_eq!(w.state().edited_text_selection(), Some(selection), "{what}: the caret and the selection stay");
}

/// The characters of the shape as they are shown, and each field with the place it stands.
fn shown(w: &Window, id: u32) -> (String, Vec<(usize, String)>) {
    let view = shown_text_view(w.state().session().document().unwrap(), 1, id).unwrap();
    (view.chars, view.fields.iter().map(|f| (f.at, f.text.clone())).collect())
}

fn tab(w: &Window) -> String {
    w.state().window_state()["tab"].as_str().unwrap().to_owned()
}

fn collapsed(w: &Window) -> bool {
    w.state().element("ribbon.expand").is_some()
}

#[test]
fn a_press_on_the_insert_tab_keeps_the_selection_and_a_symbol_takes_its_place() {
    let (mut w, id) = selecting(5, 1);
    press(&mut w, "tab.Insert");
    assert_eq!(tab(&w), "Insert");
    assert_open(&w, id, (5, 6), "after the tab");
    press(&mut w, "ribbon.Insert.SymbolInsertGallery");
    w.rest();
    press(&mut w, "menu.SymbolEuro");
    assert_eq!(shown(&w, id).0, "Page \u{20ac}of the plan", "in the place of the selected space");
    type_text(&mut w, "!");
    close(&mut w);
    assert_eq!(shown(&w, id).0, "Page \u{20ac}!of the plan", "typing goes on behind the sign");
}

#[test]
fn a_press_on_the_insert_tab_keeps_the_caret_and_a_field_stands_there() {
    let (mut w, id) = selecting(5, 0);
    press(&mut w, "tab.Insert");
    assert_open(&w, id, (5, 5), "after the tab");
    press(&mut w, "ribbon.Insert.FieldInsert");
    w.rest();
    press(&mut w, "field.category.page");
    press(&mut w, "field.field.page_number");
    press(&mut w, "field.ok");
    assert_eq!(shown(&w, id), (TEXT.to_owned(), vec![(5, "1".to_owned())]), "at the caret, not at the end");
    close(&mut w);
}

#[test]
fn a_press_on_the_empty_part_of_the_tab_row_keeps_the_box() {
    let (mut w, id) = selecting(5, 1);
    let help = w.state().element("tab.Help").expect("Help, the last tab").rect;
    let comments = w.state().element("tab_end.Comments").expect("Comments").rect;
    assert!(comments.left() - help.right() > 20.0, "set up: the row has an empty part, {help:?} {comments:?}");
    click(&mut w, pos2((help.right() + comments.left()) / 2.0, help.center().y));
    w.rest();
    assert_open(&w, id, (5, 6), "after the empty part of the row");
    close(&mut w);
}

#[test]
fn more_tabs_and_its_menu_keep_the_box() {
    let (mut w, id) = typing(TEXT, [420.0, 700.0]);
    put_caret(&mut w, 5);
    assert!(w.state().edited_text_caret().is_some(), "set up: the box is drawn, so that a press away from it could end the edit");
    press(&mut w, "tab.overflow");
    assert_open(&w, id, (5, 5), "after More tabs");
    press(&mut w, "tab.overflow.Help");
    assert_eq!(tab(&w), "Help");
    assert_open(&w, id, (5, 5), "after a tab of the menu");
    close(&mut w);
}

#[test]
fn a_double_click_on_a_tab_and_a_folded_ribbon_keep_the_box() {
    let (mut w, id) = selecting(5, 1);
    let insert = w.state().element("tab.Insert").expect("Insert").rect.center();
    click(&mut w, insert);
    click(&mut w, insert);
    w.rest();
    assert!(collapsed(&w), "the double click folded the ribbon");
    assert_open(&w, id, (5, 6), "after the double click");
    press(&mut w, "tab.Home");
    assert!(!collapsed(&w), "a press on a tab of a folded ribbon unfolds it");
    assert_open(&w, id, (5, 6), "after a tab of the folded ribbon");
    press(&mut w, "ribbon.collapse");
    press(&mut w, "ribbon.expand");
    assert!(!collapsed(&w), "the control that unfolds it");
    assert_open(&w, id, (5, 6), "after the control that unfolds it");
    close(&mut w);
}

/// File leads to the File view and Comments and Share do nothing yet: a press on any of them ends the edit, as before.
#[test]
fn a_press_on_file_comments_or_share_ends_the_edit_and_keeps_the_text() {
    for end in ["tab.File", "tab_end.Comments", "tab_end.Share"] {
        let (mut w, id) = selecting(5, 1);
        type_text(&mut w, "7");
        press(&mut w, end);
        w.rest();
        assert!(w.state().edited_text_shape().is_none(), "{end}: the edit has ended");
        assert_eq!(shown(&w, id).0, "Page 7of the plan", "{end}: the text is kept");
        if end == "tab.File" {
            assert_eq!(w.state().window_state()["backstage"], "Home", "the File view opened");
        }
    }
}

#[test]
fn a_press_on_the_page_still_ends_the_edit() {
    let (mut w, id) = selecting(5, 1);
    click_at(&mut w, 1.0, 1.0);
    assert!(w.state().edited_text_shape().is_none(), "the edit has ended");
    assert_eq!(shown(&w, id).0, TEXT);
}

/// Alt, then the letter of the tab, as on the keyboard alone.
#[test]
fn the_keys_of_a_tab_keep_the_box() {
    let (mut w, id) = selecting(5, 1);
    w.ctx.set_os(OperatingSystem::Nix);
    w.rest();
    alt_tap(&mut w);
    assert!(w.state().element("keytip.N").is_some(), "the boxes show, with Insert on N");
    typed(&mut w, Key::N, "n");
    assert_eq!(tab(&w), "Insert");
    assert_open(&w, id, (5, 6), "after the keys of the tab");
    assert_eq!(shown(&w, id).0, TEXT, "the letter is a key of the boxes, not text");
}
