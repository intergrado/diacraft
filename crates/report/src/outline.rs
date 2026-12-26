//! The numbers of the listed headings of a report.

use crate::anchor::Anchor;
use crate::block::Block;
use crate::limits::MAX_HEADING_LEVEL;
use crate::report::Report;
use crate::run::Run;
use crate::text_kind::TextKind;

/// The heading levels counted.
const LEVELS: usize = MAX_HEADING_LEVEL as usize;

/// The listed headings of a report with their numbers. Numbers stand here only: every writer takes them from here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outline {
    entries: Vec<Entry>,
}

/// One listed heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The number, such as `1.2.3`.
    pub number: String,
    /// The level, 1 to 9.
    pub level: u8,
    /// The text of the heading, its line breaks as spaces.
    pub text: String,
    /// The heading's anchor, or one made for it from its block index.
    pub anchor: Anchor,
    /// The index of the heading among the report's blocks.
    pub block: usize,
}

impl Outline {
    /// The outline of `report`.
    pub fn of(report: &Report) -> Outline {
        let mut counters = [0; LEVELS];
        let listed = report.blocks().iter().enumerate().filter_map(|(block, found)| {
            let Block::Text { kind: TextKind::Heading { level, anchor, listed: true }, runs } = found else {
                return None;
            };
            let depth = count(&mut counters, *level);
            let number: Vec<String> = counters.iter().take(depth).map(u32::to_string).collect();
            let anchor = anchor.clone().unwrap_or_else(|| Anchor::new("heading", &[u32::try_from(block).unwrap_or(u32::MAX)]));
            Some(Entry { number: number.join("."), level: *level, text: plain(runs), anchor, block })
        });
        Outline { entries: listed.collect() }
    }

    /// The headings, in the order of the report.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
}

/// Counts a heading of `level`: a level that was skipped counts as 1, the deeper ones start over. Gives how many counters the number has.
fn count(counters: &mut [u32; LEVELS], level: u8) -> usize {
    let depth = usize::from(level.clamp(1, MAX_HEADING_LEVEL));
    for (at, counter) in counters.iter_mut().enumerate() {
        *counter = match (at + 1).cmp(&depth) {
            std::cmp::Ordering::Less => (*counter).max(1),
            std::cmp::Ordering::Equal => counter.saturating_add(1),
            std::cmp::Ordering::Greater => 0,
        };
    }
    depth
}

/// The text of the runs, its line breaks as spaces.
fn plain(runs: &[Run]) -> String {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    text.replace("\r\n", " ").replace(['\n', '\r'], " ")
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/report/src/outline/tests.rs"]
mod tests;
