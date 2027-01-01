//! Changes to a page's source, each at the place of what it replaces, made in one pass.

use std::cmp::Reverse;
use std::ops::Range;

/// The changes to make. One that lies inside another is made only when the outer one takes the inner one's part of the source ([`Edits::slice`]).
#[derive(Default)]
pub(super) struct Edits {
    list: Vec<(Range<usize>, String)>,
}

impl Edits {
    /// Puts `with` in place of `range`.
    pub(super) fn replace(&mut self, range: Range<usize>, with: impl Into<String>) {
        self.list.push((range, with.into()));
    }

    /// Puts `what` before the byte `at`.
    pub(super) fn insert(&mut self, at: usize, what: impl Into<String>) {
        self.replace(at..at, what);
    }

    /// `source` with every change made.
    pub(super) fn apply(&self, source: &str) -> String {
        self.slice(source, 0..source.len())
    }

    /// The part `range` of `source` with the changes that lie wholly inside it.
    pub(super) fn slice(&self, source: &str, range: Range<usize>) -> String {
        let mut within: Vec<&(Range<usize>, String)> = self.list.iter().filter(|(at, _)| at.start >= range.start && at.end <= range.end).collect();
        within.sort_by_key(|(at, _)| (at.start, Reverse(at.end)));
        let mut out = String::new();
        let mut done = range.start;
        for (at, with) in within {
            if at.start < done {
                continue;
            }
            out.push_str(source.get(done..at.start).unwrap_or_default());
            out.push_str(with);
            done = at.end;
        }
        out.push_str(source.get(done..range.end).unwrap_or_default());
        out
    }
}
