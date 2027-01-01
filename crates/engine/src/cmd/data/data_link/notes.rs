//! What a person is told beside the table of an import.

/// What a person is told beside the table: the formula cells that had no saved result.
pub(in crate::cmd) fn notes(blank_formulas: usize) -> Vec<String> {
    match blank_formulas {
        0 => Vec::new(),
        n => vec![crate::counted!(
            n,
            "{n} formula cell had no saved result and was read as blank",
            "{n} formula cells had no saved result and were read as blank"
        )],
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/data/data_link/notes/tests.rs"]
mod tests;
