//! Whether Scroll Lock is on, as the system the window runs on tells it (`docs/commands/window.md`, "Scrolling").
//!
//! The window's toolkit passes no state of this key, so the program gives the window its system's ([`ScrollLock`]), as it gives the clipboard. The window asks when an arrow key,
//! Page Up or Page Down is pressed in the drawing, and at no other time.

use crate::app::DiacraftApp;

/// The state of the Scroll Lock key, as a system tells it. Asked on the window's thread.
pub trait ScrollLock {
    /// Whether the lock is on. `None` when the system cannot tell, or has not told within a short, bounded time: the window then takes it as off.
    fn is_on(&mut self) -> Option<bool>;
}

/// The key of the system the window runs on, and what it last said.
#[derive(Default)]
pub(crate) struct LockKey {
    /// `None` on a system with no such key, or with no way to ask for it.
    host: Option<Box<dyn ScrollLock>>,
    told: Option<bool>,
}

impl LockKey {
    /// Asks whether the lock is on, for the press of a key that it changes. A system that cannot tell means off.
    pub(crate) fn ask(&mut self) -> bool {
        self.told = self.host.as_mut().and_then(|host| host.is_on());
        self.told.unwrap_or(false)
    }

    /// What the system said when it was last asked; `None` when it could not tell, or was not asked yet.
    pub(crate) fn told(&self) -> Option<bool> {
        self.told
    }
}

impl DiacraftApp {
    /// A window whose arrow keys, Page Up and Page Down scroll while `key` says that Scroll Lock is on. `None`: this system has no such key, or no way to ask for it.
    pub fn with_scroll_lock(mut self, key: Option<Box<dyn ScrollLock>>) -> DiacraftApp {
        self.ui.scroll.lock = LockKey { host: key, told: None };
        self
    }
}
