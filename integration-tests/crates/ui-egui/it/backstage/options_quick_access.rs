//! File, Options, Quick Access Toolbar: the commands at the left, the toolbar at the right, and what OK keeps of the two.
//! The pointer and the keys are given to egui as a person's would be.

use std::sync::Arc;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use eframe::App;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::dialogs::enter_key::focus_on;
use crate::edit::text::editing::{key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, elements_named, input, move_to, press, run_command, window};

const PAGE: &str = "Quick Access Toolbar";
const WIDE: [f32; 2] = [1600.0, 900.0];
const FIRST: [&str; 3] = ["file.save", "edit.undo", "edit.redo"];

/// A window on a drawing whose settings are in `host`. Its frames are a quarter of a second apart, so that two clicks in turn are never one double click.
fn start(host: &Arc<MemoryHost>, size: [f32; 2]) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = window(DiacraftApp::new(session, None).with_prefs(profile), size);
    w.rest();
    w
}

fn open_page(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": PAGE}));
    w.rest();
}

fn hit(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn usable(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Two clicks in a row on the element `name`.
fn double_click(w: &mut Window, name: &str) {
    let pos: Pos2 = rect_of(w, name).center();
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false, true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.rest();
}

/// The ids of the rows drawn with `prefix`, from the top.
fn drawn(w: &Window, prefix: &str) -> Vec<String> {
    let mut rows = elements_named(w, prefix);
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    rows.into_iter().filter_map(|(name, ..)| name.strip_prefix(prefix).map(str::to_owned)).collect()
}

/// The toolbar's buttons as the page has them, at the right.
fn right(w: &Window) -> Vec<String> {
    drawn(w, "options.qat.entry.")
}

/// The toolbar the window has, whatever the dialog shows.
fn toolbar(w: &Window) -> Vec<String> {
    w.state().window_state()["quickAccess"]["buttons"].as_array().unwrap().iter().map(|b| b["id"].as_str().unwrap().to_owned()).collect()
}

fn quick_access(w: &Window) -> Value {
    w.state().window_state()["quickAccess"].clone()
}

/// Every command listed at the left, the rows out of view too, as `(id, name)`.
fn listed(w: &Window) -> Vec<(String, String)> {
    w.state().options_dialog_quick_access_listed().expect("the dialog is open")
}

fn ids_of(rows: &[(String, String)]) -> Vec<&str> {
    rows.iter().map(|(id, _)| id.as_str()).collect()
}

fn choose_source(w: &mut Window, source: &str) {
    hit(w, "options.qat.source");
    hit(w, &format!("options.qat.source.{source}"));
}

/// Puts `words` in the box over the list, over what it held.
fn narrow(w: &mut Window, words: &str) {
    hit(w, "options.qat.search");
    key(w, Key::A, ctrl());
    if words.is_empty() {
        key(w, Key::Backspace, Modifiers::NONE);
    } else {
        type_text(w, words);
    }
}

fn painted(w: &Window) -> Vec<String> {
    fn walk(shape: &egui::Shape, into: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, into)),
            egui::Shape::Text(text) => into.push(text.galley.text().to_owned()),
            _ => {}
        }
    }
    let mut found = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut found));
    found
}

/// Opens the page, takes Italic from Home, puts it after Save and moves it to the end.
fn italic_to_the_end(w: &mut Window) {
    open_page(w);
    assert_eq!(right(w), FIRST);
    choose_source(w, "Home");
    narrow(w, "italic");
    hit(w, "options.qat.command.Italic");
    hit(w, "options.qat.entry.file.save");
    hit(w, "options.qat.add");
    assert_eq!(right(w), ["file.save", "Italic", "edit.undo", "edit.redo"]);
    hit(w, "options.qat.down");
    hit(w, "options.qat.down");
    assert_eq!(right(w), ["file.save", "edit.undo", "edit.redo", "Italic"]);
    assert!(!usable(w, "options.qat.down"), "Italic is the last");
    assert!(usable(w, "options.qat.up"));
}

/// V7 by pointer: Cancel leaves the toolbar, OK keeps it, and Reset with OK gives the first three again.
#[test]
fn italic_from_home_is_added_and_moved_and_only_ok_keeps_it() {
    let mut w = start(&Arc::default(), WIDE);
    italic_to_the_end(&mut w);
    hit(&mut w, "options.cancel");
    assert_eq!(toolbar(&w), FIRST);
    italic_to_the_end(&mut w);
    hit(&mut w, "options.ok");
    assert_eq!(toolbar(&w), ["file.save", "edit.undo", "edit.redo", "Italic"]);
    assert!(w.state().element("qat.Italic").is_some(), "the title bar has the button");
    open_page(&mut w);
    hit(&mut w, "options.qat.reset");
    assert_eq!(right(&w), FIRST);
    assert_eq!(toolbar(&w).len(), 4, "nothing is sent before OK");
    hit(&mut w, "options.ok");
    assert_eq!(toolbar(&w), FIRST);
}

/// V7 by keys: the lists take the arrows and a letter, and Enter presses the row chosen.
#[test]
fn the_lists_and_the_buttons_work_by_keys() {
    let mut w = start(&Arc::default(), WIDE);
    open_page(&mut w);
    w.get_by_label("Buttons on the toolbar").focus();
    w.rest();
    key(&mut w, Key::Home, Modifiers::NONE);
    assert!(usable(&w, "options.qat.remove"), "Save is chosen");
    w.get_by_label("Commands to choose").focus();
    w.rest();
    type_text(&mut w, "i");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(right(&w), ["file.save", "Italic", "edit.undo", "edit.redo"]);
    focus_on(&mut w, "options.qat.down", "Move Down");
    key(&mut w, Key::Space, Modifiers::NONE);
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(right(&w), ["file.save", "edit.undo", "edit.redo", "Italic"]);
    w.get_by_label("Buttons on the toolbar").focus();
    w.rest();
    key(&mut w, Key::Home, Modifiers::NONE);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(right(&w), ["file.save", "edit.redo", "Italic"], "Enter on the toolbar's list removes the row chosen");
    focus_on(&mut w, "options.ok", "OK");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(toolbar(&w), ["file.save", "edit.redo", "Italic"]);
}

/// Home, End and the page keys move the choice at the left.
#[test]
fn home_and_end_choose_the_first_and_the_last_command() {
    let mut w = start(&Arc::default(), WIDE);
    run_command(&mut w, "window.quickAccess", json!({"set": []}));
    open_page(&mut w);
    let popular = listed(&w);
    w.get_by_label("Commands to choose").focus();
    w.rest();
    key(&mut w, Key::End, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(right(&w).last().map(String::as_str), popular.last().map(|(id, _)| id.as_str()));
    key(&mut w, Key::Home, Modifiers::NONE);
    key(&mut w, Key::PageDown, Modifiers::NONE);
    key(&mut w, Key::PageUp, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(right(&w).last().map(String::as_str), popular.first().map(|(id, _)| id.as_str()));
}

/// A double-click at the left adds, and at the right removes.
#[test]
fn a_double_click_adds_at_the_left_and_removes_at_the_right() {
    let mut w = start(&Arc::default(), WIDE);
    open_page(&mut w);
    narrow(&mut w, "italic");
    double_click(&mut w, "options.qat.command.Italic");
    assert_eq!(right(&w), ["file.save", "edit.undo", "edit.redo", "Italic"]);
    double_click(&mut w, "options.qat.entry.Italic");
    assert_eq!(right(&w), FIRST);
    assert_eq!(toolbar(&w), FIRST);
}

/// Every source: not empty, no entry twice, each one can stand on the toolbar and has a name, and the names are sorted.
#[test]
fn every_source_lists_buttons_that_can_be_added() {
    let mut w = start(&Arc::default(), WIDE);
    open_page(&mut w);
    hit(&mut w, "options.qat.source");
    let sources = drawn(&w, "options.qat.source.");
    assert!(sources.len() >= 12, "{sources:?}");
    assert_eq!(&sources[..2], ["popular", "all"]);
    key(&mut w, Key::Escape, Modifiers::NONE);
    for source in &sources {
        choose_source(&mut w, source);
        let rows = listed(&w);
        assert!(!rows.is_empty(), "{source} is empty");
        let mut ids = ids_of(&rows);
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), rows.len(), "{source} lists an entry twice");
        let names: Vec<String> = rows.iter().map(|(_, name)| name.to_lowercase()).collect();
        assert!(names.windows(2).all(|two| two[0] <= two[1]), "{source} is not sorted: {names:?}");
        assert!(names.iter().all(|name| !name.is_empty()), "{source} has a row with no name");
        assert!(!ids.contains(&"ThemesGallery") && !ids.contains(&"Themes"), "{source} lists a gallery");
        for chunk in ids.chunks(60) {
            run_command(&mut w, "window.quickAccess", json!({"set": chunk}));
        }
    }
    choose_source(&mut w, "Home");
    assert!(ids_of(&listed(&w)).contains(&"Bold"));
    choose_source(&mut w, "popular");
    let popular = listed(&w);
    for id in [
        "file.new",
        "window.openView",
        "file.save",
        "file.print",
        "edit.undo",
        "edit.redo",
        "Spelling",
        "FindDialog",
        "Bold",
        "Italic",
        "Underline",
        "ObjectsGroup",
    ] {
        assert!(ids_of(&popular).contains(&id), "{id} is popular: {popular:?}");
    }
    for id in ["ObjectBringToFront", "ObjectSendToBack", "ZoomFitToWindow", "ShapeDataWindowShowHide", "Help"] {
        assert!(ids_of(&popular).contains(&id), "{id} is popular: {popular:?}");
    }
    assert_eq!(popular.len(), 17);
}

/// The box narrows the list by the words typed, the English name counting too, and empty gives all again.
#[test]
fn the_box_narrows_the_list_by_the_words_typed() {
    let mut w = start(&Arc::default(), WIDE);
    open_page(&mut w);
    choose_source(&mut w, "all");
    let all = listed(&w);
    assert!(all.len() > 100, "All Commands has every command: {}", all.len());
    narrow(&mut w, "ital");
    let some = listed(&w);
    assert!(ids_of(&some).contains(&"Italic"), "{some:?}");
    assert!(some.len() < all.len() / 4, "{some:?}");
    assert!(some.iter().all(|(_, name)| name.to_lowercase().contains("ital")), "{some:?}");
    narrow(&mut w, "");
    assert_eq!(listed(&w), all);
    run_command(&mut w, "window.options", json!({"close": true}));
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    open_page(&mut w);
    narrow(&mut w, "italic");
    assert!(ids_of(&listed(&w)).contains(&"Italic"), "the English name counts in German: {:?}", listed(&w));
}

/// A command already on the toolbar cannot be added again.
#[test]
fn a_command_on_the_toolbar_greys_add() {
    let mut w = start(&Arc::default(), WIDE);
    open_page(&mut w);
    assert!(!usable(&w, "options.qat.add"), "nothing is chosen");
    narrow(&mut w, "save");
    hit(&mut w, "options.qat.command.file.save");
    assert!(!usable(&w, "options.qat.add"), "Save stands there already");
}

/// With 64 buttons, Add is greyed and says why.
#[test]
fn sixty_four_buttons_grey_add_and_say_why() {
    let mut w = start(&Arc::default(), WIDE);
    open_page(&mut w);
    choose_source(&mut w, "all");
    let all = listed(&w);
    let full: Vec<&str> = ids_of(&all).into_iter().filter(|id| *id != "Italic").take(64).collect();
    run_command(&mut w, "window.quickAccess", json!({"set": full}));
    run_command(&mut w, "window.options", json!({"close": true}));
    open_page(&mut w);
    narrow(&mut w, "italic");
    hit(&mut w, "options.qat.command.Italic");
    assert!(!usable(&w, "options.qat.add"));
    let at = rect_of(&w, "options.qat.add").center();
    move_to(&mut w, at);
    move_to(&mut w, at);
    for _ in 0..12 {
        w.step();
    }
    assert!(painted(&w).iter().any(|t| t.contains("64 buttons")), "{:?}", painted(&w));
}

/// Remove chooses the next button, and Up and Down are greyed at the ends.
#[test]
fn remove_chooses_the_next_button() {
    let mut w = start(&Arc::default(), WIDE);
    open_page(&mut w);
    hit(&mut w, "options.qat.entry.file.save");
    assert!(!usable(&w, "options.qat.up"), "Save is the first");
    hit(&mut w, "options.qat.remove");
    assert_eq!(right(&w), ["edit.undo", "edit.redo"]);
    assert!(usable(&w, "options.qat.remove"), "the next one is chosen");
    hit(&mut w, "options.qat.remove");
    hit(&mut w, "options.qat.remove");
    assert!(right(&w).is_empty());
    assert!(!usable(&w, "options.qat.remove"));
}

/// Reset gives the first three, on the title bar and shown, and only after OK.
#[test]
fn reset_gives_the_first_three_shown_above_the_ribbon_only_after_ok() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = start(&host, WIDE);
    let nine = ["Cut", "Copy", "Bold", "Italic", "Underline", "Strikethrough", "FontDialog", "ParagraphDialog", "FormatPainter"];
    run_command(&mut w, "window.quickAccess", json!({"set": nine}));
    run_command(&mut w, "window.quickAccess", json!({"below": true, "hidden": true}));
    open_page(&mut w);
    hit(&mut w, "options.qat.reset");
    assert_eq!(right(&w), FIRST);
    assert_eq!(quick_access(&w)["below"], json!(true), "nothing is sent before OK");
    assert_eq!(toolbar(&w).len(), 9);
    hit(&mut w, "options.cancel");
    assert_eq!(toolbar(&w).len(), 9);
    open_page(&mut w);
    hit(&mut w, "options.qat.reset");
    hit(&mut w, "options.ok");
    assert_eq!(toolbar(&w), FIRST);
    assert_eq!((quick_access(&w)["below"].clone(), quick_access(&w)["hidden"].clone()), (json!(false), json!(false)));
    assert!(rect_of(&w, "qat.Save").bottom() < 60.0, "on the title bar");
}

/// The box for the place below the ribbon is sent by OK.
#[test]
fn the_box_for_the_place_below_the_ribbon_is_sent_by_ok() {
    let mut w = start(&Arc::default(), WIDE);
    open_page(&mut w);
    hit(&mut w, "options.qat.below");
    assert_eq!(quick_access(&w)["below"], json!(false));
    hit(&mut w, "options.ok");
    assert_eq!(quick_access(&w)["below"], json!(true));
}

/// OK with nothing changed writes nothing.
#[test]
fn ok_with_nothing_changed_writes_nothing() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = start(&host, WIDE);
    open_page(&mut w);
    hit(&mut w, "options.ok");
    host.set_config("# mark\n");
    open_page(&mut w);
    hit(&mut w, "options.ok");
    for _ in 0..30 {
        w.step();
    }
    assert_eq!(host.config_text().as_deref(), Some("# mark\n"));
}

/// OK in one window, and another window of the program has the toolbar.
#[test]
fn another_window_of_the_program_has_the_toolbar() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut first = start(&host, WIDE);
    open_page(&mut first);
    narrow(&mut first, "italic");
    double_click(&mut first, "options.qat.command.Italic");
    hit(&mut first, "options.ok");
    first.state_mut().on_exit();
    let second = start(&host, WIDE);
    assert_eq!(toolbar(&second), ["file.save", "edit.undo", "edit.redo", "Italic"]);
    assert!(second.state().element("qat.Italic").is_some());
}

/// The menus' rows that customize the toolbar open the page.
#[test]
fn the_rows_of_the_two_menus_open_the_page() {
    let mut w = start(&Arc::default(), WIDE);
    for (at, row) in [("ribbon.Home.Bold", "menu.RibbonCustomizeQuickAccess"), ("qat.Save", "menu.QuickAccessCustomize")] {
        let pos = rect_of(&w, at).center();
        for _ in 0..3 {
            move_to(&mut w, pos);
        }
        for pressed in [true, false] {
            input(&mut w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        }
        w.rest();
        assert!(usable(&w, row), "{row} is live");
        hit(&mut w, row);
        assert_eq!(w.state().options_dialog_tab(), Some(PAGE), "{row}");
        run_command(&mut w, "window.options", json!({"close": true}));
        w.rest();
    }
}

/// The two lists stand side by side in a wide window, over each other in a narrow one, and OK stays in view.
#[test]
fn the_lists_stand_beside_each_other_or_over_each_other() {
    for size in [WIDE, [480.0, 360.0]] {
        let mut w = start(&Arc::default(), size);
        open_page(&mut w);
        let (left, at_right) = (rect_of(&w, "options.qat.commands"), rect_of(&w, "options.qat.entries"));
        if size == WIDE {
            assert!(left.right() <= at_right.left(), "beside each other: {left:?} {at_right:?}");
        } else {
            assert!(left.bottom() <= at_right.top(), "over each other: {left:?} {at_right:?}");
        }
        let ok = rect_of(&w, "options.ok");
        assert!(ok.bottom() <= size[1] && ok.right() <= size[0], "OK stays in view: {ok:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
