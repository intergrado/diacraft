//! The export's gate as a test uses it, behind the `test-support` feature: the window holds each export's thread at it until the test opens it, and tells what the held export was asked.

use std::sync::Arc;

use crate::app::DiacraftApp;
use crate::canvas::preview_worker::PreviewHold;

impl DiacraftApp {
    /// Holds the thread of each export at `hold` before it works. For a window with no host for files, whose exports run on threads of their own.
    pub fn with_export_hold(mut self, hold: Arc<PreviewHold>) -> DiacraftApp {
        self.exporting.hold = Some(hold);
        self
    }

    /// The parameters of the export under way, for a test that holds it.
    pub fn exporting_params(&self) -> Option<serde_json::Value> {
        self.exporting.job.as_ref().map(|job| job.params.clone())
    }
}
