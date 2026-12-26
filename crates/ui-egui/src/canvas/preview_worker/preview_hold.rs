//! A gate in front of a worker thread, for a test that wants to say when a preview is made or an export is written: while it is closed the thread holds each job it has taken, and runs it when
//! the gate opens.

use std::sync::{Condvar, Mutex, PoisonError};

/// A gate in front of a worker thread, for a test that wants to say when a preview is made or an export is written: while it is closed the thread holds each job it has taken, and runs it
/// when the gate opens. A window without one does its work as soon as it can.
pub struct PreviewHold {
    closed: Mutex<bool>,
    opened: Condvar,
}

impl PreviewHold {
    pub(crate) fn wait_open(&self) {
        let mut closed = self.closed.lock().unwrap_or_else(PoisonError::into_inner);
        while *closed {
            closed = self.opened.wait(closed).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/preview_worker/preview_hold/seams.rs"]
mod seams;
