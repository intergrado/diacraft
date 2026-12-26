//! Insert, Symbol: **Recently used symbols**: the last sixteen symbols put in, under
//! the character code of More Symbols, kept with the person's settings.

use std::sync::Arc;

use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use egui::{Event, Modifiers, PointerButton, Pos2};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::edit_window_with;
use crate::insert::symbol_dialog::{drawn, face_at, select_a_shape, shown_text, six_window, symbols};
use crate::support::{Rest, Window, move_to, press, run_command};

/// The list of recent symbols that the dialog, opened and closed again, shows.
fn recent(w: &mut Window) -> Json {
    run_command(w, "window.symbols", json!({}));
    let list = symbols(w)["recent"].clone();
    run_command(w, "window.symbols", json!({"close": true}));
    list
}

fn put(w: &mut Window, text: &str) {
    run_command(w, "window.symbol", json!({"text": text}));
}

/// Each character of `text` as a word of its own, in the order given.
fn each(text: &str) -> Json {
    json!(text.chars().map(String::from).collect::<Vec<_>>())
}

/// A window with the person's settings in `host`, a shape selected.
fn window_on(host: &Arc<MemoryHost>) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_prefs(profile));
    select_a_shape(&mut w);
    w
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

/// **V49**.
#[test]
fn seventeen_symbols_leave_sixteen_newest_first_and_the_third_again_stands_first_once() {
    let (mut w, _) = six_window();
    assert_eq!(recent(&mut w), json!([]));
    run_command(&mut w, "window.symbols", json!({}));
    assert!(!drawn(&w, "symbol.recent.0"), "no row while there are none");
    run_command(&mut w, "window.symbols", json!({"close": true}));
    for c in "abcdefghijklmnopq".chars() {
        put(&mut w, &c.to_string());
    }
    run_command(&mut w, "window.symbols", json!({}));
    assert_eq!(symbols(&w)["recent"], each("qponmlkjihgfedcb"));
    for at in 0..16 {
        assert!(drawn(&w, &format!("symbol.recent.{at}")), "cell {at}");
    }
    assert!(!drawn(&w, "symbol.recent.16"));
    run_command(&mut w, "window.symbols", json!({"close": true}));
    put(&mut w, "c");
    assert_eq!(recent(&mut w), each("cqponmlkjihgfedb"), "first, and once");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_list_is_there_after_a_new_start() {
    let host = Arc::new(MemoryHost::default());
    let mut first = window_on(&host);
    put(&mut first, "\u{a9}");
    put(&mut first, "\u{20ac}");
    first.state_mut().prefs_mut().unwrap().flush().unwrap();
    drop(first);
    assert!(host.config_text().unwrap().contains("recent_symbols"), "{:?}", host.config_text());
    let mut second = window_on(&host);
    assert_eq!(recent(&mut second), each("\u{20ac}\u{a9}"));
    assert_eq!(second.state().ui_panics(), 0);
}

#[test]
fn a_row_of_the_symbol_menu_and_the_special_characters_count() {
    let (mut w, _) = six_window();
    press(&mut w, "ribbon.Insert.SymbolInsertGallery");
    press(&mut w, "menu.SymbolEuro");
    w.rest();
    assert_eq!(recent(&mut w), each("\u{20ac}"));
    run_command(&mut w, "window.symbols", json!({"tab": "special"}));
    press(&mut w, "symbol.special.2014");
    press(&mut w, "symbol.insert");
    w.rest();
    assert_eq!(recent(&mut w), each("\u{2014}\u{20ac}"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_refused_insert_and_a_text_of_several_characters_add_nothing() {
    let (mut w, id) = six_window();
    put(&mut w, "ab");
    assert_eq!(shown_text(&w, id), "xab");
    assert_eq!(recent(&mut w), json!([]), "several characters are no symbol");
    run_command(&mut w, "window.editText", json!({"id": id}));
    crate::edit::text::editing::key(&mut w, egui::Key::A, Modifiers::COMMAND);
    run_command(&mut w, "window.symbols", json!({"code": "41"}));
    w.state_mut().execute("shape.protect", &json!({"ids": [id], "locks": {"text_edit": true}})).unwrap();
    press(&mut w, "symbol.insert");
    w.rest();
    assert!(symbols(&w)["error"].as_str().is_some_and(|words| words.contains("locked")), "the locked text keeps its characters: {}", symbols(&w));
    assert_eq!(shown_text(&w, id), "xab");
    run_command(&mut w, "window.symbols", json!({"close": true}));
    assert!(symbols(&w).is_null(), "the open dialog closes, also when its text was locked meanwhile");
    // The dialog opens no more for the locked text, so the list is read when the lock is off again.
    let refused = w.state_mut().execute("window.symbols", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("locked"), "{refused}");
    w.state_mut().execute("shape.protect", &json!({"ids": [id], "locks": {"text_edit": false}})).unwrap();
    assert_eq!(recent(&mut w), json!([]), "a refused insert adds nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A character that the face chosen lacks goes in with no face, and the grid stays where it is.
#[test]
fn a_recent_character_that_the_font_lacks_is_chosen_where_the_grid_stands_and_writes_no_face() {
    let (mut w, id) = six_window();
    put(&mut w, "\u{a9}");
    let before = face_at(&mut w, id, 0);
    run_command(&mut w, "window.symbols", json!({"font": "Six", "subset": "Basic Latin"}));
    press(&mut w, "symbol.recent.0");
    w.rest();
    assert_eq!(symbols(&w)["selected"], "\u{a9}");
    assert_eq!(symbols(&w)["code"], "00A9");
    assert_eq!(symbols(&w)["subset"], "Basic Latin", "Six lacks the sign, so the grid stays");
    press(&mut w, "symbol.insert");
    w.rest();
    assert_eq!(shown_text(&w, id), "x\u{a9}\u{a9}");
    assert_eq!(face_at(&mut w, id, 2), before, "no face is written");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_recent_character_that_the_font_has_goes_to_its_block_and_keeps_the_face() {
    let (mut w, id) = six_window();
    put(&mut w, "\u{20ac}");
    run_command(&mut w, "window.symbols", json!({"font": "Six", "subset": "Basic Latin"}));
    press(&mut w, "symbol.recent.0");
    w.rest();
    assert_eq!(symbols(&w)["subset"], "Currency Symbols", "as a typed code does");
    assert_eq!(symbols(&w)["selected"], "\u{20ac}");
    press(&mut w, "symbol.insert");
    w.rest();
    assert_eq!(shown_text(&w, id), "x\u{20ac}\u{20ac}");
    assert_eq!(face_at(&mut w, id, 2), json!("Six"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_double_click_on_a_recent_character_puts_it_in() {
    let (mut w, id) = six_window();
    put(&mut w, "\u{a9}");
    run_command(&mut w, "window.symbols", json!({}));
    let at = w.state().element("symbol.recent.0").expect("the row").rect.center();
    double_click_at(&mut w, at);
    assert!(symbols(&w).is_null());
    assert_eq!(shown_text(&w, id), "x\u{a9}\u{a9}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window without settings keeps its list for its life, whichever of its drawing windows is in front.
#[test]
fn the_list_of_a_window_with_no_settings_goes_from_one_drawing_window_to_the_other() {
    let (mut w, _) = six_window();
    put(&mut w, "\u{a9}");
    w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).unwrap();
    w.rest();
    select_a_shape(&mut w);
    assert_eq!(recent(&mut w), each("\u{a9}"), "the second drawing's window offers it");
    put(&mut w, "\u{b1}");
    run_command(&mut w, "window.showView", json!({"view": 1}));
    assert_eq!(recent(&mut w), each("\u{b1}\u{a9}"), "and the first one has both");
    assert_eq!(w.state().ui_panics(), 0);
}
