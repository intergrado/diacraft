//! What recovery shows the tests, behind the `test-support` feature.

use std::time::Duration;

use super::Deadline;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the recovery worker, or the store of the page, has an answer still to give (a scan, a copy being written, read or discarded), a copy that was let go is still being taken away, or a version of a
    /// drawing closed without saving is being written or listed. For tests and agents.
    pub fn recovery_working(&self) -> bool {
        self.recovery.worker.is_some()
            || !self.recovery.cleaning.wait(Deadline::after(Duration::ZERO))
            || self.recovery.keeping.is_running()
            || self.recovery.keeping.has_ended()
            || self.recovery.scan
            || self.recovery.remove_kept.is_some()
            || self.recovery.pages.is_waiting()
    }

    /// Whether a thread writes the version of a drawing closed without saving. For tests.
    pub fn recovery_keeping(&self) -> bool {
        self.recovery.keeping.is_running()
    }

    /// Sets how long the end of the window waits for the versions of drawings closed without saving. For tests.
    pub fn set_recovery_keep_wait(&mut self, wait: Duration) {
        self.recovery.keep_wait = Some(wait);
    }
}
