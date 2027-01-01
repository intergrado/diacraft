//! The compositor's selections as they come, from the data-control watcher of `wl-clipboard-rs`.

use wl_clipboard_rs::watch::Watcher;

use super::changes::{Stop, Watching};

/// The selections of the session's compositor, one for each change.
pub(super) struct Selections(pub(super) Watcher);

impl Watching for Selections {
    fn stopper(&self) -> Stop {
        let handle = self.0.cancel_handle();
        Box::new(move || handle.cancel())
    }

    fn next(&mut self) -> bool {
        // Only that there is one matters: nothing of it is read.
        matches!(self.0.next_event(), Ok(Some(_)))
    }
}
