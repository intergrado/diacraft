//! Insert, Symbol, More Symbols: every character of a font by Unicode block, and the box **Character
//! code**. The faces are made in the test, so what they hold is known.

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diacraft_engine::measure::{SharedFonts, scan_fonts_with, set_measure_fonts};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::{GlyphSpec, SynthFont};
use diacraft_ui_egui::font_list::Scan;
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use serde_json::{Value as Json, json};

use crate::dialogs::enter_key::focus_on;
use crate::edit::text::editing::{edit_window_with, key, key_without_waiting, type_text};
use crate::ribbon::keytips::{alt_tap, typed};
use crate::support::{Rest, Window, elements_named, move_to, press, run_command};

/// The font "Six": A, B, a space, the euro, one third, a face that smiles and the soft hyphen, which shows nothing.
const SIX: &str = "AB \u{20ac}\u{2153}\u{1f600}\u{ad}";

/// The characters of the set Common.
const COMMON: &str = "©®™°±×÷µ¶§†‡•…‰′″¿¡«»‹›“”‘’„–—¼½¾¹²³№";

const WIDE: [f32; 2] = [1400.0, 900.0];

fn state(w: &Window) -> Json {
    w.state().window_state()
}

pub(crate) fn symbols(w: &Window) -> Json {
    state(w)["symbols"].clone()
}

pub(crate) fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

pub(crate) fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// A rectangle with the text "x", selected, on the Insert tab. → the shape.
pub(crate) fn select_a_shape(w: &mut Window) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    w.state_mut().execute("shape.set_text", &json!({"id": id, "text": "x"})).unwrap();
    w.state_mut().execute("edit.select", &json!({"ids": [id]})).unwrap();
    run_command(w, "window.tab", json!({"tab": "Insert"}));
    id
}

/// A window whose fonts are the bundled ones and `more`, with a shape selected.
fn window_with_fonts(more: &[SynthFont]) -> (Window, u32) {
    let mut db = FontDb::bundled();
    for face in more {
        assert_eq!(db.add_font_data(face.build()).added, 1, "{}", face.family);
    }
    let names = db.families();
    let list: Scan = Arc::new(move || names.clone());
    let fonts = SharedFonts::ready(Arc::new(db));
    let mut w = edit_window_with(WIDE, |app| app.with_font_scan(list).with_font_watch(fonts));
    let id = select_a_shape(&mut w);
    (w, id)
}

pub(crate) fn six_window() -> (Window, u32) {
    window_with_fonts(&[SynthFont::new("Six").chars(SIX, 600)])
}

/// The text of shape `id` of the first page.
pub(crate) fn shown_text(w: &Window, id: u32) -> String {
    diacraft_engine::draw::text_view(w.state().session().document().unwrap(), 1, id).unwrap().chars
}

/// The face of the character `at` of shape `id`.
pub(crate) fn face_at(w: &mut Window, id: u32, at: usize) -> Json {
    let look = w.state_mut().execute("shape.formatting", &json!({"ids": [id], "page": 1, "start": at, "end": at + 1})).unwrap();
    look["shapes"][0]["font"].clone()
}

/// The codes of the characters the grid drew, in order.
fn cells(w: &Window) -> Vec<String> {
    let mut codes: Vec<String> =
        elements_named(w, "symbol.char.").into_iter().map(|(name, ..)| name.trim_start_matches("symbol.char.").to_owned()).collect();
    codes.sort_unstable();
    codes
}

/// Types `code` in the box in place of what it holds, and ends with Enter.
fn type_code(w: &mut Window, code: &str) {
    press(w, "symbol.code");
    w.rest();
    type_text(w, code);
    key(w, Key::Enter, Modifiers::NONE);
}

/// The list of subsets is the sets and then the blocks the face has a character in; a block shows what the face draws; a code goes to its
/// block, and a code that goes nowhere leaves the grid and says why.
#[test]
fn a_block_shows_what_the_face_draws_and_a_code_goes_to_its_block() {
    let (mut w, _) = six_window();
    run_command(&mut w, "window.symbols", json!({"font": "Six"}));
    assert_eq!(symbols(&w)["font"], "Six");
    assert_eq!(symbols(&w)["loading"], false);
    assert_eq!(symbols(&w)["blocks"], json!(["Basic Latin", "Currency Symbols", "Number Forms", "Emoticons"]));
    press(&mut w, "symbol.subset");
    w.rest();
    assert!(drawn(&w, "symbol.set.common") && drawn(&w, "symbol.set.shapes"));
    assert!(!drawn(&w, "symbol.block.latin-1_supplement"), "the soft hyphen shows nothing, so the block is not listed");
    press(&mut w, "symbol.block.basic_latin");
    w.rest();
    assert_eq!(symbols(&w)["subset"], "Basic Latin");
    assert_eq!(cells(&w), ["0041", "0042"], "the space is not a character to pick");
    type_code(&mut w, "20ac");
    assert_eq!(symbols(&w)["subset"], "Currency Symbols");
    assert_eq!(symbols(&w)["selected"], "\u{20ac}");
    assert!(symbols(&w)["note"].is_null());
    assert!(!symbols(&w).is_null(), "the Enter that ends the code does not insert");
    type_code(&mut w, "U+1F600");
    assert_eq!(symbols(&w)["subset"], "Emoticons");
    assert_eq!(symbols(&w)["selected"], "\u{1f600}");
    for (code, why) in [
        ("4E2D", "U+4E2D is not in Six"),
        ("D800", "U+D800 is half of a surrogate pair, not a character"),
        ("110000", "U+110000 is past the last character, U+10FFFF"),
        ("xyz", "That is no character code: use hexadecimal digits, such as 00A9"),
        ("20", "U+0020 has nothing to show"),
    ] {
        type_code(&mut w, code);
        assert_eq!(symbols(&w)["subset"], "Emoticons", "{code}");
        assert_eq!(symbols(&w)["note"], why, "{code}");
        assert!(drawn(&w, "symbol.code.note"), "{code}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_dialog_opens_on_the_whole_set_common_and_a_change_of_font_keeps_the_subset_or_goes_to_common() {
    let (mut w, _) = window_with_fonts(&[SynthFont::new("Six").chars(SIX, 600), SynthFont::new("Plain").chars("AB ", 600)]);
    run_command(&mut w, "window.symbols", json!({"font": "Six"}));
    assert_eq!(symbols(&w)["subset"], "Common", "though Six has none of its characters");
    for c in COMMON.chars() {
        assert!(drawn(&w, &format!("symbol.char.{:04X}", u32::from(c))), "{c}");
    }
    run_command(&mut w, "window.symbols", json!({"subset": "Basic Latin"}));
    run_command(&mut w, "window.symbols", json!({"font": "Plain"}));
    assert_eq!(symbols(&w)["subset"], "Basic Latin", "Plain has the block too");
    run_command(&mut w, "window.symbols", json!({"font": "Six", "subset": "Emoticons"}));
    run_command(&mut w, "window.symbols", json!({"font": "Plain"}));
    assert_eq!(symbols(&w)["subset"], "Common", "Plain has no emoticon");
    for refused in [json!({"font": "No Such Font"}), json!({"subset": "No Such Block"})] {
        let why = w.state_mut().execute("window.symbols", &refused).unwrap_err().to_string();
        assert!(why.contains("No Such"), "{why}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn insert_from_a_block_writes_the_face_and_from_a_set_of_a_lacking_face_none() {
    let (mut w, id) = six_window();
    let before = face_at(&mut w, id, 0);
    run_command(&mut w, "window.symbols", json!({"font": "Six", "code": "20ac"}));
    assert_eq!(symbols(&w)["selected"], "\u{20ac}");
    press(&mut w, "symbol.insert");
    w.rest();
    assert!(symbols(&w).is_null());
    assert_eq!(shown_text(&w, id), "x\u{20ac}");
    assert_eq!(face_at(&mut w, id, 1), json!("Six"));
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Insert text"));
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "window.symbols", json!({"font": "Six"}));
    press(&mut w, "symbol.char.00A9");
    w.rest();
    press(&mut w, "symbol.insert");
    w.rest();
    assert_eq!(shown_text(&w, id), "x\u{a9}");
    assert_eq!(face_at(&mut w, id, 1), before, "Six lacks the sign, so no face is written");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_keyboard_alone_goes_from_the_menu_to_the_text() {
    let (mut w, id) = six_window();
    alt_tap(&mut w);
    typed(&mut w, Key::N, "n");
    typed(&mut w, Key::U, "u");
    w.rest();
    let row = w.state().element("menu.SymbolsDialog").expect("the Symbol menu is open").rect;
    for _ in 0..40 {
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        let focused = w.ctx.memory(|m| m.focused()).and_then(|at| w.ctx.read_response(at)).map(|r| r.rect);
        if focused.is_some_and(|at| row.contains(at.center())) {
            break;
        }
    }
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!symbols(&w).is_null(), "the dialog is open");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(symbols(&w)["selected"], "\u{ae}");
    key(&mut w, Key::Home, Modifiers::NONE);
    assert_eq!(symbols(&w)["selected"], "\u{a9}");
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(symbols(&w)["selected"], "\u{2116}");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(symbols(&w).is_null());
    assert_eq!(shown_text(&w, id), "x\u{2116}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn escape_in_the_font_list_closes_the_list_and_not_the_dialog() {
    let (mut w, _) = six_window();
    run_command(&mut w, "window.symbols", json!({}));
    press(&mut w, "symbol.font");
    w.rest();
    assert!(drawn(&w, "symbol.font.filter"));
    type_text(&mut w, "six");
    assert!(drawn(&w, "symbol.font.item.Six"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "symbol.font.filter"), "the list is closed");
    assert!(!symbols(&w).is_null(), "the dialog is not");
    press(&mut w, "symbol.font");
    w.rest();
    type_text(&mut w, "six");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(symbols(&w)["font"], "Six", "Enter takes the first font found");
    assert!(!symbols(&w).is_null(), "and inserts nothing");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(symbols(&w).is_null());
    assert_eq!(w.state().ui_panics(), 0);
}

/// A face of an East Asian font lists tens of thousands of characters: the grid lays out those in view and the face is read once.
#[test]
fn a_face_of_forty_thousand_characters_costs_what_the_view_holds() {
    let mut many = SynthFont::new("Many");
    many.glyphs =
        (0x2_0000..0x2_0000 + 40_000).filter_map(char::from_u32).map(|ch| GlyphSpec { ch, advance: 1000, outline: true, picture: false }).collect();
    let (mut w, _) = window_with_fonts(&[many]);
    diacraft_ui_egui::work::reset();
    run_command(&mut w, "window.symbols", json!({"font": "Many", "code": "20000"}));
    assert_eq!(symbols(&w)["selected"], "\u{20000}");
    let in_view = cells(&w).len();
    assert!(in_view > 0 && in_view <= 8 * 17, "{in_view} cells noted");
    for _ in 0..5 {
        key(&mut w, Key::PageDown, Modifiers::NONE);
    }
    assert!(cells(&w).len() <= 8 * 17);
    assert_eq!(diacraft_ui_egui::work::work().symbol_face_reads, 1, "one read of the face, however many frames");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The faces are read off the window's thread: a read that hangs leaves a dialog that says so and closes.
#[test]
fn a_font_that_is_still_being_read_leaves_the_dialog_usable() {
    let (release, gate) = channel::<()>();
    let gate = Mutex::new(gate);
    let fonts = scan_fonts_with(move || {
        // Held until the test lets it go, or for a minute.
        let _ = gate.lock().map(|rx| rx.recv_timeout(Duration::from_secs(60)));
        FontDb::bundled()
    });
    let list: Scan = Arc::new(|| vec!["Test Sans".to_owned()]);
    let mut w = edit_window_with(WIDE, |app| app.with_font_watch(fonts.clone()).with_font_scan(list));
    select_a_shape(&mut w);
    // No wait: the window would wait for the read that is held.
    w.state_mut().execute("window.symbols", &json!({})).unwrap();
    for _ in 0..4 {
        w.step();
    }
    assert!(drawn(&w, "symbol.loading"));
    assert_eq!(symbols(&w)["loading"], true);
    assert!(!enabled(&w, "symbol.insert"));
    press(&mut w, "symbol.close");
    assert!(symbols(&w).is_null());
    release.send(()).unwrap();
    set_measure_fonts(None);
    assert_eq!(w.state().ui_panics(), 0);
}

fn loading_window_with_recent() -> (Window, u32, std::sync::mpsc::Sender<()>) {
    let (release, gate) = channel::<()>();
    let gate = Mutex::new(gate);
    let fonts = scan_fonts_with(move || {
        let _ = gate.lock().map(|rx| rx.recv_timeout(Duration::from_secs(60)));
        FontDb::bundled()
    });
    let list: Scan = Arc::new(|| vec!["Test Sans".to_owned()]);
    let mut w = edit_window_with(WIDE, |app| app.with_font_watch(fonts.clone()).with_font_scan(list));
    let id = select_a_shape(&mut w);
    w.state_mut().execute("window.symbol", &json!({"text": "\u{a9}"})).unwrap();
    w.state_mut().execute("window.symbols", &json!({})).unwrap();
    for _ in 0..4 {
        w.step();
    }
    assert_eq!(symbols(&w)["loading"], true);
    assert!(drawn(&w, "symbol.recent.0"), "the recent symbol is shown while the face loads");
    (w, id, release)
}

fn double_click_without_waiting(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false, true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
}

#[test]
fn a_double_click_on_a_recent_symbol_while_the_face_is_read_inserts_nothing() {
    let (mut w, id, release) = loading_window_with_recent();
    let before = shown_text(&w, id);
    let pos = w.state().element("symbol.recent.0").expect("the recent symbol is drawn").rect.center();
    double_click_without_waiting(&mut w, pos);
    assert_eq!(shown_text(&w, id), before, "nothing goes in while the face is still being read");
    assert!(!symbols(&w).is_null(), "the dialog stays open");
    assert!(symbols(&w)["error"].as_str().is_some_and(|why| why.contains("font is still being read")), "{}", symbols(&w));
    release.send(()).unwrap();
    set_measure_fonts(None);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn enter_on_a_recent_symbol_while_the_face_is_read_inserts_nothing() {
    let (mut w, id, release) = loading_window_with_recent();
    let before = shown_text(&w, id);
    press(&mut w, "symbol.recent.0");
    assert_eq!(symbols(&w)["selected"], "\u{a9}");
    key_without_waiting(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shown_text(&w, id), before, "nothing goes in while the face is still being read");
    assert!(!symbols(&w).is_null(), "the dialog stays open");
    assert!(symbols(&w)["error"].as_str().is_some_and(|why| why.contains("font is still being read")), "{}", symbols(&w));
    release.send(()).unwrap();
    set_measure_fonts(None);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Enter on a button that has the keyboard presses that button, and not Insert as well.
#[test]
fn enter_on_the_close_button_inserts_nothing() {
    let (mut w, id) = six_window();
    run_command(&mut w, "window.symbols", json!({"code": "41"}));
    assert_eq!(symbols(&w)["selected"], "A");
    focus_on(&mut w, "symbol.close", "Close");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(symbols(&w).is_null());
    assert_eq!(shown_text(&w, id), "x");
    assert_eq!(w.state().ui_panics(), 0);
}
