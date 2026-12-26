//! A text as the structure of a file says it to a person who listens to it.

/// `source` in one line, without the control characters a file's structure cannot hold, and cut after `most` characters.
pub(crate) fn spoken(source: &str, most: usize) -> String {
    source
        .chars()
        .take(most)
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}') { ' ' } else { c })
        .collect()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/pdf/src/spoken/tests.rs"]
mod tests;
