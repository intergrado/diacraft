//! The replacement list of one language as the window holds it: as it was read, and as the person has made it.

use diacraft_engine::{MAX_ROWS, Replacements};
use serde_json::{Value, json};

/// The pairs of one language. Both lists stand in the order of the typed text, which no two rows share.
pub(super) struct Pairs {
    start: Vec<(String, String)>,
    now: Vec<(String, String)>,
    /// Why the person's list of the language cannot be read; no change is made to it then.
    problem: Option<String>,
}

impl Pairs {
    pub(super) fn new(mut rows: Vec<(String, String)>, problem: Option<String>) -> Pairs {
        rows.sort();
        Pairs { start: rows.clone(), now: rows, problem }
    }

    pub(super) fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    pub(super) fn rows(&self) -> &[(String, String)] {
        &self.now
    }

    /// The row typed as `typed`, or the place where it would stand.
    pub(super) fn position(&self, typed: &str) -> Result<usize, usize> {
        self.now.binary_search_by(|(row, _)| row.as_str().cmp(typed))
    }

    /// Whether Add, or Replace, changes the list: both boxes hold text a row can take, and the row of that typed text does not say it already.
    pub(super) fn can_add(&self, typed: &str, replacement: &str) -> bool {
        if self.problem.is_some() || replacement.is_empty() || Replacements::default().set(typed, replacement).is_err() {
            return false;
        }
        match self.position(typed) {
            Ok(at) => self.now.get(at).is_some_and(|(_, was)| was != replacement),
            Err(_) => self.now.len() < MAX_ROWS,
        }
    }

    /// Puts the pair in the list, in place of the row of that typed text. → the row it stands in now, where the list changed.
    pub(super) fn add(&mut self, typed: &str, replacement: &str) -> Option<usize> {
        if !self.can_add(typed, replacement) {
            return None;
        }
        let row = (typed.to_owned(), replacement.to_owned());
        match self.position(typed) {
            Ok(at) => *self.now.get_mut(at)? = row,
            Err(at) => self.now.insert(at, row),
        }
        self.position(typed).ok()
    }

    /// Takes the row typed as `typed` out. → whether there was one to take.
    pub(super) fn delete(&mut self, typed: &str) -> bool {
        match self.position(typed) {
            Ok(at) if self.problem.is_none() => {
                self.now.remove(at);
                true
            }
            _ => false,
        }
    }

    /// The commands that make the engine's list what the window's is: the rows taken out first, so that a full list takes the new ones.
    pub(super) fn changes(&self, language: &str) -> Vec<(&'static str, Value)> {
        let removed = self.start.iter().filter(|(typed, _)| self.position(typed).is_err());
        let removed = removed.map(|(typed, _)| ("autocorrect.remove_entry", json!({"language": language, "typed": typed})));
        let put = self.now.iter().filter(|row| self.start.binary_search(row).is_err());
        let put =
            put.map(|(typed, replacement)| ("autocorrect.set_entry", json!({"language": language, "typed": typed, "replacement": replacement})));
        removed.chain(put).collect()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/proof/auto_correct/pairs/tests.rs"]
mod tests;
