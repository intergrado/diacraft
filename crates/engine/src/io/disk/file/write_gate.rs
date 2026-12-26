//! A gate a job's writes go through, so that whoever ends the job knows that no file is half written.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::SaveError;

thread_local! {
    /// The gate this thread's writes go through.
    static GATE: RefCell<Option<Arc<WriteGate>>> = const { RefCell::new(None) };
}

/// A gate in front of the writes of a job on a thread of its own: [`WriteGate::shut`] refuses the writes that have not begun, and says whether one is under way, which is never cut off (a write
/// cut off leaves its temporary file behind, `write_target`). Each job has a gate of its own.
#[derive(Debug, Default)]
pub struct WriteGate {
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    shut: bool,
    writing: bool,
}

impl WriteGate {
    /// Runs `body` with this thread's writes going through the gate, and puts back the gate the thread had.
    pub fn around<T>(self: &Arc<Self>, body: impl FnOnce() -> T) -> T {
        let before = GATE.replace(Some(Arc::clone(self)));
        let out = body();
        GATE.replace(before);
        out
    }

    /// Refuses every write that has not begun. → whether none is under way, so that the job can be let go now.
    pub fn shut(&self) -> bool {
        let mut state = self.state();
        state.shut = true;
        !state.writing
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn enter(&self) -> Result<(), SaveError> {
        let mut state = self.state();
        if state.shut {
            return Err(SaveError::Stopped);
        }
        state.writing = true;
        Ok(())
    }

    fn leave(&self) {
        self.state().writing = false;
    }
}

/// Runs the write of a file through this thread's gate, if it has one.
pub(super) fn guarded<T>(write: impl FnOnce() -> Result<T, SaveError>) -> Result<T, SaveError> {
    let Some(gate) = GATE.with_borrow(Clone::clone) else { return write() };
    gate.enter()?;
    let written = write();
    gate.leave();
    written
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/file/write_gate/tests.rs"]
mod tests;
