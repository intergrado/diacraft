//! Whether Scroll Lock is on, as the browser says it with a key ([`ScrollLock`], the window's host for it).
//!
//! The event of every key carries the state of the locks. The page keeps what the event of the last arrow key, Page Up or Page Down said, and the window reads that in the
//! frame that acts on the key. The browser is asked at no other time.

#[cfg(target_arch = "wasm32")]
pub(crate) mod web;

use std::cell::Cell;
use std::rc::Rc;

use diacraft_ui_egui::ScrollLock;

/// The names a browser gives the keys that the lock changes, those of the number pad too.
const KEYS: [&str; 6] = ["ArrowDown", "ArrowLeft", "ArrowRight", "ArrowUp", "PageDown", "PageUp"];

/// What the event of the last of these keys said of Scroll Lock. A clone is the same one: the page's listener holds one and the window the other.
#[derive(Clone, Default)]
pub struct LastKey(Rc<Cell<Option<bool>>>);

impl LastKey {
    /// The key that the browser calls `key` went down. When the lock changes it, `on` reads from its event whether Scroll Lock is on.
    pub fn key_down(&self, key: &str, on: impl FnOnce() -> bool) {
        if KEYS.contains(&key) {
            self.0.set(Some(on()));
        }
    }
}

impl ScrollLock for LastKey {
    fn is_on(&mut self) -> Option<bool> {
        self.0.get()
    }
}
