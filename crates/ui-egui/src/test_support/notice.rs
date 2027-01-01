//! What the status bar's notice tells the tests' support: the whole text of a failure said. In the program, the hook does nothing.

use diacraft_engine::EngineError;

/// Keeps the words of `error` for a test: the program keeps nothing.
pub(crate) fn failure_said(_error: &EngineError) {}
