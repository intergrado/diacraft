//! What is said when a print did not work.

use diacraft_engine::EngineError;
use diacraft_i18n::tl;

/// The words a person is told when `file.print` did not work: the engine's reason, without the command's name. A bug's text is not told.
pub(super) fn print_refusal(error: EngineError) -> String {
    match error {
        EngineError::Internal { .. } => tl!("DiaCraft met an internal problem while printing. Please report this bug.").to_owned(),
        other => crate::commands::refusal::refusal_words(&other),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/print/print_refusal/tests.rs"]
mod tests;
