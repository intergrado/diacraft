//! The print's gate as a test uses it, behind the `test-support` feature: the window holds each PDF print's thread at it until the test opens it.

use std::sync::Arc;

use crate::app::DiacraftApp;
use crate::canvas::preview_worker::PreviewHold;

impl DiacraftApp {
    /// Holds the thread of each print to a PDF at `hold` before it works. For a window with no host for files, whose prints run on threads of their own.
    pub fn with_print_hold(mut self, hold: Arc<PreviewHold>) -> DiacraftApp {
        self.ui.print.hold = Some(hold);
        self
    }
}
