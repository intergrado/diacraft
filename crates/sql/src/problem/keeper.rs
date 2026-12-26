//! The first problems of a script, whatever the order they are found in.

use std::collections::BTreeMap;

use super::{Problem, ProblemCode};
use crate::clean;
use crate::places::places;

/// Keeps the first problems of a script by their places and counts them all. Some are found only once the whole script is read.
#[derive(Debug)]
pub(crate) struct Keeper {
    /// By the byte of the text each is at, then by how many were told before it.
    kept: BTreeMap<(usize, u64), Kept>,
    most: usize,
    count: u64,
}

/// What is kept of a problem beside its place.
#[derive(Debug)]
struct Kept {
    code: ProblemCode,
    table: Option<String>,
    found: String,
}

impl Keeper {
    pub(crate) fn new(most: usize) -> Keeper {
        Keeper { kept: BTreeMap::new(), most, count: 0 }
    }

    pub(crate) fn count(&self) -> u64 {
        self.count
    }

    /// Counts a problem at byte `at`, and keeps it when it is among the first. `found` is text of the script.
    pub(crate) fn tell(&mut self, at: usize, code: ProblemCode, table: Option<&str>, found: &str) {
        let place = (at, self.count);
        self.count = self.count.saturating_add(1);
        if self.kept.len() >= self.most {
            if self.kept.last_key_value().is_none_or(|(last, _)| *last < place) {
                return;
            }
            self.kept.pop_last();
        }
        self.kept.insert(place, Kept { code, table: table.map(str::to_owned), found: clean::found(found) });
    }

    /// Takes the problems kept, in the order of `text`.
    pub(crate) fn take(&mut self, text: &str) -> Vec<Problem> {
        let kept = std::mem::take(&mut self.kept);
        let places = places(text, kept.keys().map(|(at, _)| *at));
        let problem =
            |(kept, (line, column)): (Kept, (usize, usize))| Problem { line, column, code: kept.code, table: kept.table, found: kept.found };
        kept.into_values().zip(places).map(problem).collect()
    }
}
