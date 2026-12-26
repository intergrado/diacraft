//! Insert, Symbol, More Symbols, the tab **Special Characters**: the
//! eighteen dashes, spaces and signs by name, put in by the mouse and by the keyboard, in the face the text has.

use diacraft_engine::Session;
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value as Json, json};

use crate::edit::text::editing::key;
use crate::insert::symbol_dialog::{drawn, enabled, face_at, shown_text, six_window, symbols};
use crate::support::{Rest, TempDir, Window, move_to, press, run_command};

/// The codes and the names, in the list's order.
const ROWS: [(&str, &str); 18] = [
    ("2014", "Em dash"),
    ("2013", "En dash"),
    ("2011", "Nonbreaking hyphen"),
    ("00AD", "Optional hyphen"),
    ("2003", "Em space"),
    ("2002", "En space"),
    ("2009", "Thin space"),
    ("00A0", "Nonbreaking space"),
    ("2026", "Ellipsis"),
    ("2018", "Opening single quotation mark"),
    ("2019", "Closing single quotation mark"),
    ("201C", "Opening double quotation mark"),
    ("201D", "Closing double quotation mark"),
    ("00A9", "Copyright"),
    ("00AE", "Registered"),
    ("2122", "Trade mark"),
    ("00A7", "Section"),
    ("00B6", "Paragraph"),
];

/// The character of a code written as the list writes it.
fn character(code: &str) -> String {
    char::from_u32(u32::from_str_radix(code, 16).unwrap()).unwrap().to_string()
}

/// A double click at `pos`: two presses and releases in one frame.
fn double_click_at(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false, true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.rest();
}

fn double_click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    double_click_at(w, at);
}

fn editing(w: &Window) -> Json {
    w.state().window_state()["editingText"].clone()
}

#[test]
fn the_tab_lists_the_eighteen_characters_by_name_and_code_and_the_keys_walk_the_list() {
    let (mut w, _) = six_window();
    run_command(&mut w, "window.symbols", json!({"tab": "special"}));
    assert_eq!(symbols(&w)["tab"], "special");
    assert!(drawn(&w, "symbol.tab.symbols") && drawn(&w, "symbol.tab.special"));
    assert!(drawn(&w, "symbol.insert") && drawn(&w, "symbol.close"), "Insert and Close stand under both tabs");
    assert!(!drawn(&w, "symbol.code") && !drawn(&w, "symbol.font"), "the parts of the Symbols tab are not on view");
    for (code, name) in ROWS {
        assert!(w.query_by_label(&format!("{name} {code}")).is_some(), "{name} {code}");
    }
    assert!(!enabled(&w, "symbol.insert"), "nothing is chosen");
    for (code, _) in ROWS {
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        assert_eq!(symbols(&w)["selected"], character(code), "{code}");
        assert!(drawn(&w, &format!("symbol.special.{code}")), "{code} is scrolled into view");
    }
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(symbols(&w)["selected"], character("00B6"), "the last row stays");
    key(&mut w, Key::Home, Modifiers::NONE);
    assert_eq!(symbols(&w)["selected"], character("2014"));
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(symbols(&w)["selected"], character("00B6"));
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(symbols(&w)["selected"], character("00A7"));
    assert!(enabled(&w, "symbol.insert"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// V48, last line: the face chosen on the first tab is not given to a character of this one.
#[test]
fn the_em_dash_by_double_click_goes_over_the_selection_and_writes_no_face() {
    let (mut w, id) = six_window();
    let before = face_at(&mut w, id, 0);
    run_command(&mut w, "window.editText", json!({"id": id}));
    key(&mut w, Key::A, Modifiers::COMMAND);
    run_command(&mut w, "window.symbols", json!({"font": "Six"}));
    press(&mut w, "symbol.tab.special");
    w.rest();
    assert_eq!(symbols(&w)["tab"], "special");
    double_click_on(&mut w, "symbol.special.2014");
    assert!(symbols(&w).is_null(), "the dialog closes");
    assert_eq!(shown_text(&w, id), "\u{2014}", "in place of the characters selected");
    assert_eq!(editing(&w), true, "the box opens again");
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Insert text"));
    assert_eq!(face_at(&mut w, id, 0), before, "no Font cell is written");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_keyboard_alone_changes_the_tab_and_puts_the_em_dash_in() {
    let (mut w, id) = six_window();
    let before = face_at(&mut w, id, 0);
    run_command(&mut w, "window.symbols", json!({"font": "Six"}));
    w.get_by_label("Special Characters").focus();
    w.rest();
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(symbols(&w)["tab"], "special", "Enter on the tab's button changes the tab and inserts nothing");
    assert!(!symbols(&w).is_null());
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(symbols(&w).is_null());
    assert_eq!(shown_text(&w, id), "x\u{2014}");
    assert_eq!(face_at(&mut w, id, 1), before, "no Font cell is written");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_nonbreaking_space_stays_u_00a0_after_a_save_and_an_open() {
    let (mut w, id) = six_window();
    run_command(&mut w, "window.symbols", json!({"tab": "special"}));
    press(&mut w, "symbol.special.00A0");
    w.rest();
    assert_eq!(symbols(&w)["selected"], "\u{a0}");
    press(&mut w, "symbol.insert");
    w.rest();
    assert_eq!(shown_text(&w, id), "x\u{a0}");
    let dir = TempDir::new("symbol-special");
    let path = dir.file("nbsp.diacraft");
    let path = path.to_str().unwrap();
    run_command(&mut w, "file.save_as", json!({"path": path}));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path})).unwrap();
    let text = diacraft_engine::draw::text_view(session.document().unwrap(), 1, id).unwrap().chars;
    assert_eq!(text, "x\u{a0}", "a nonbreaking space, not a space");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_program_that_asks_to_insert_with_no_row_chosen_is_refused() {
    let (mut w, id) = six_window();
    let why = w.state_mut().execute("window.symbols", &json!({"tab": "special", "insert": true})).unwrap_err().to_string();
    assert!(why.contains("no character is chosen"), "{why}");
    let why = w.state_mut().execute("window.symbols", &json!({"tab": "Dingbats"})).unwrap_err().to_string();
    assert!(why.contains("Dingbats"), "{why}");
    assert_eq!(shown_text(&w, id), "x");
    // A font, a subset and a code are of the first tab, which they bring to the front.
    run_command(&mut w, "window.symbols", json!({"code": "41"}));
    assert_eq!(symbols(&w)["tab"], "symbols");
    assert_eq!(symbols(&w)["selected"], "A");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_dialog_opens_on_the_tab_symbols() {
    let (mut w, _) = six_window();
    run_command(&mut w, "window.symbols", json!({}));
    assert_eq!(symbols(&w)["tab"], "symbols");
    assert!(drawn(&w, "symbol.code"));
    run_command(&mut w, "window.symbols", json!({"tab": "special"}));
    run_command(&mut w, "window.symbols", json!({"close": true}));
    run_command(&mut w, "window.symbols", json!({}));
    assert_eq!(symbols(&w)["tab"], "symbols");
    assert_eq!(w.state().ui_panics(), 0);
}
