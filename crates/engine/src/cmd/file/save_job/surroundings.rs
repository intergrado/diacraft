//! What a thread works under for a session.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::Session;
use crate::draw::worked::{WORKED_STEPS, WorkedBudget};
use crate::error::{EngineError, Result, shown_panic};
use crate::file_access::ScopeHandle;
use crate::memory::Budget;
use crate::session::guard;

/// What a thread works under for a session: the session's memory budget, the folders automation may reach and the count of the panics that were caught.
#[derive(Clone)]
pub(super) struct Surroundings {
    budget: Budget,
    scope: ScopeHandle,
    panics: Arc<AtomicU64>,
}

impl Surroundings {
    /// Those of the calling thread, which works for `s`.
    pub(super) fn of(s: &Session) -> Surroundings {
        Surroundings { budget: s.budget().clone(), scope: ScopeHandle::capture(), panics: s.panic_count() }
    }

    /// The folders that were in force on the thread that began the save.
    pub(super) fn scope(&self) -> ScopeHandle {
        self.scope.clone()
    }

    /// Runs `work` on this thread as the session runs a command: on its budget, within the folders that were in force, and with a panic an error of `cmd` in words.
    pub(super) fn run<T>(&self, cmd: &str, work: impl FnOnce() -> Result<T>) -> Result<T> {
        let _budget = self.budget.enter();
        self.scope.clone().run(|| {
            let _worked = WorkedBudget::new(WORKED_STEPS).enter();
            guard::catch_panic(work).unwrap_or_else(|msg| {
                self.panics.fetch_add(1, Ordering::Relaxed);
                Err(EngineError::Internal { cmd: cmd.to_owned(), msg: shown_panic(&msg) })
            })
        })
    }
}
