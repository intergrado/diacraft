//! The caller's side of a queued request.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, PoisonError};

use serde_json::{Map, Value};

use super::{ErrorFields, QUEUED};

const GIVEN_UP: u8 = 2;

/// The caller's side of a queued request.
pub struct Ticket {
    pub(super) state: Arc<AtomicU8>,
    pub(super) error_fields: ErrorFields,
}

impl Ticket {
    /// Stops waiting for the request. `true`: the window had not taken it, so it never runs, and the caller
    /// can say "timeout, it will not run" and retry without the work being done twice. `false`: the window
    /// has taken it (or has finished it); what came of it is not known to the caller.
    pub fn give_up(&self) -> bool {
        self.state.compare_exchange(QUEUED, GIVEN_UP, Ordering::SeqCst, Ordering::SeqCst).is_ok()
    }

    /// What the error that the request was answered with says to a program beside its words ([`diacraft_engine::EngineError::fields`]). Empty for a request that worked, for an error that is its
    /// words alone and before the answer has come.
    pub fn error_fields(&self) -> Map<String, Value> {
        self.error_fields.lock().unwrap_or_else(PoisonError::into_inner).take().unwrap_or_default()
    }
}
