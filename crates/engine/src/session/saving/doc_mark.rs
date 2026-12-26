//! What tells one open document from another, for as long as a session holds any state of it.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use crate::memory::Hold;

/// What tells one open document from another, for as long as a session holds any state of it. Every clone of a state shares the mark of its document, and a document that takes the place of
/// another has a mark of its own, so a save that was begun finds the drawing again, or finds that it is gone.
///
/// **The mark hands over the memory of a drawing that goes while a save still holds it**: the session counts the drawing while it has it, and the save's hold is nothing. When the last state
/// goes, the hold becomes what the session counted, so the process counts the drawing once at any time.
#[derive(Debug, Default)]
pub(crate) struct DocMark(Mutex<Option<Heir>>);

/// The hold of the save that the memory of the document goes to, and how much that is.
#[derive(Debug)]
struct Heir {
    hold: Weak<Hold>,
    bytes: u64,
}

impl DocMark {
    /// Names `hold` as the one that counts `bytes` once the document is gone, in the place of any named before it.
    pub(super) fn leave_to(&self, hold: &Arc<Hold>, bytes: u64) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(Heir { hold: Arc::downgrade(hold), bytes });
    }
}

impl Drop for DocMark {
    fn drop(&mut self) {
        let heir = self.0.get_mut().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(heir) = heir
            && let Some(hold) = heir.hold.upgrade()
        {
            hold.set(heir.bytes);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/saving/doc_mark/tests.rs"]
mod tests;
