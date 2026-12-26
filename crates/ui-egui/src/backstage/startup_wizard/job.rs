//! The background job that prepares a new drawing: its progress, its answer, and the parameters to run it again.

use std::sync::Arc;
use std::sync::mpsc::Receiver;

use diacraft_engine::startup_wizard::{Prepared, Progress};
use serde_json::Value;

pub(super) struct Job {
    pub(super) progress: Arc<Progress>,
    pub(super) done: Receiver<diacraft_engine::Result<Prepared>>,
    /// The parameters it runs with, to run it again once a stencil's file it needs has come, and how many times it has waited.
    pub(super) params: Arc<Value>,
    pub(super) waits: u8,
}

/// What makes a setup's drawing in place of [`Prepared::create`].
pub(super) type Builder = Arc<dyn Fn(Value, Arc<Progress>, bool) -> diacraft_engine::Result<Prepared> + Send + Sync>;

impl Drop for Job {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}
