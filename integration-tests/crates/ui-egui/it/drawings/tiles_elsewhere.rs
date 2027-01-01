//! The windows side by side in a page of a browser, on a Mac and in Japanese.

use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::shortcuts::KeyTaker;
use diacraft_ui_egui::{Browser, DiacraftApp};
use egui::os::OperatingSystem;
use egui::{Key, Modifiers};
use serde_json::json;

use super::side_by_side::tiles;
use super::strip::{beside, front, new_view, state};
use crate::edit::text::editing::key;
use crate::files::saving::{ctrl, ctrl_shift};
use crate::host::page_host::Page;
use crate::support::{Rest, Window, click, fast_window, mac_window, run_command};

fn app() -> DiacraftApp {
    DiacraftApp::new(landscape_session(), None).with_inline_pictures(bundled_drawer())
}

fn arrangement(w: &Window) -> String {
    state(w)["tiles"]["arrangement"].as_str().unwrap().to_owned()
}

/// In a page of a browser the page takes the keys from the browser, which would act on some of them (Ctrl+F5 loads the page again), and they do in the window what they do on the desktop.
#[test]
fn a_page_of_a_browser_has_the_keys_and_the_tiles() {
    let taker = KeyTaker::for_user_agent("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0 Safari/537.36");
    for (key, ctrl, shift, alt) in [
        ("F7", false, true, false),
        ("F7", true, true, false),
        ("F7", false, false, true),
        ("F7", true, false, true),
        ("F10", true, false, false),
        ("F5", true, false, false),
    ] {
        assert!(taker.takes(key, key, ctrl, false, shift, alt), "{key}, Ctrl {ctrl}, Shift {shift}, Alt {alt}");
    }
    let mut w = fast_window(app().with_page_host(Page::new(Browser::Chromium)), [1280.0, 900.0]);
    w.ctx.set_os(OperatingSystem::Nix);
    w.rest();
    beside(&mut w);
    for (pressed, modifiers, word) in [
        (Key::F7, Modifiers::SHIFT, "side_by_side"),
        (Key::F7, ctrl_shift(), "stacked"),
        (Key::F7, Modifiers::ALT, "cascade"),
        (Key::F10, ctrl(), "tabs"),
        (Key::F5, ctrl(), "cascade"),
    ] {
        key(&mut w, pressed, modifiers);
        assert_eq!(arrangement(&w), word, "{pressed:?} {modifiers:?}");
    }
    let behind = tiles(&w).into_iter().find(|(view, _)| *view == 1).unwrap().1;
    click(&mut w, behind.left_top() + egui::vec2(40.0, 10.0));
    w.rest();
    assert_eq!((front(&w).1, w.state().ui_panics()), (1, 0));
}

/// On a Mac Command stands for Ctrl, but Command+F5 is the system's: Shift+Command+F10 puts a large window back.
#[test]
fn a_mac_has_its_own_key_to_put_a_window_back() {
    let command = Modifiers { mac_cmd: true, command: true, ..Modifiers::NONE };
    let mut w = mac_window(app(), [1280.0, 900.0]);
    w.rest();
    beside(&mut w);
    key(&mut w, Key::F7, command | Modifiers::SHIFT);
    assert_eq!(arrangement(&w), "stacked");
    key(&mut w, Key::F10, command);
    assert_eq!(arrangement(&w), "tabs");
    key(&mut w, Key::F5, command);
    assert_eq!(arrangement(&w), "tabs", "Command+F5 turns VoiceOver on");
    key(&mut w, Key::F10, command | Modifiers::SHIFT);
    assert_eq!(arrangement(&w), "stacked");
}

/// In Japanese the status bar says in its words how many windows have no room, and the strips have the names of the tabs.
#[test]
fn in_japanese_the_window_says_it_in_its_words() {
    let mut w = fast_window(app().with_language_override("ja"), [640.0, 480.0]);
    w.rest();
    for _ in 0..4 {
        new_view(&mut w);
    }
    run_command(&mut w, "window.arrangeAll", json!({}));
    let words = w.state().notice().unwrap_or_default().to_owned();
    assert!(words.starts_with("3個のウィンドウ") && words.contains("タブのまま"), "{words}");
    let strips = tiles(&w).iter().map(|(view, _)| *view).collect::<Vec<_>>();
    assert!(strips.contains(&front(&w).1) && strips.len() == 2, "{strips:?}");
    assert_eq!(w.state().ui_panics(), 0);
}
