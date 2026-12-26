//! What the status bar's notice told the tests' support: the whole text of the last failure said, for a test that must know the kind of a
//! refusal, as the notice has the reason only.

use std::cell::RefCell;

use diacraft_engine::EngineError;

thread_local! {
    /// The text of the failure said last in this thread.
    pub(crate) static LAST_FAILURE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Keeps the words of `error`.
pub(crate) fn failure_said(error: &EngineError) {
    LAST_FAILURE.set(error.to_string());
}
