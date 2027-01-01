//! What the page keeps of Scroll Lock (`scroll_lock.rs`): the word of the last event of an arrow key, Page Up or Page Down, and of no other key's. The listener itself (`scroll_lock/web.rs`) is compiled by
//! `cargo xtask wasm`.

use std::cell::Cell;

use diacraft_browser::scroll_lock::LastKey;
use diacraft_ui_egui::ScrollLock;

#[test]
fn the_event_of_an_arrow_or_a_page_key_says_whether_the_lock_is_on() {
    let page = LastKey::default();
    let mut window = page.clone();
    assert_eq!(window.is_on(), None, "no key yet");
    for (key, on) in [("ArrowUp", true), ("ArrowDown", false), ("ArrowLeft", true), ("ArrowRight", false), ("PageUp", true), ("PageDown", false)] {
        page.key_down(key, || on);
        assert_eq!(window.is_on(), Some(on), "{key}");
    }
}

#[test]
fn no_other_key_s_event_is_asked() {
    let page = LastKey::default();
    let mut window = page.clone();
    page.key_down("ArrowUp", || true);
    let asked = Cell::new(0);
    for key in ["a", "ScrollLock", "Shift", "Home", "End", "Unidentified", ""] {
        page.key_down(key, || {
            asked.set(asked.get() + 1);
            false
        });
    }
    assert_eq!((window.is_on(), asked.get()), (Some(true), 0));
}
