//! The saves' gate as a test uses it, behind the `test-support` feature: the window holds each save's thread at it until the test opens it, and the frame that starts a save does not wait for it.

use std::sync::Arc;
use std::time::Duration;

use crate::app::DiacraftApp;
use crate::canvas::preview_worker::PreviewHold;

impl DiacraftApp {
    /// Holds the thread of each save at `hold` before it makes the file. For a window with no host for files, whose saves run on threads of their own.
    pub fn with_save_hold(mut self, hold: Arc<PreviewHold>) -> DiacraftApp {
        self.saving.saves.hold = Some(hold);
        self
    }

    /// Has a window that ends wait `limit` for its saves, in place of the program's limit.
    pub fn with_save_exit_wait(mut self, limit: Duration) -> DiacraftApp {
        self.saving.saves.exit_wait = Some(limit);
        self
    }
}
