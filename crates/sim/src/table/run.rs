//! The table of the run: how it went, and a row for each of its notes.

use super::{Cell, Column, Table, TableName};
use crate::level::Level;
use crate::results::Results;
use crate::run::{Ended, Limit};
use crate::scenario::Scenario;
use crate::time::TimeUnit;

/// The level, how the run ended, its length, its seed and its time unit, then the notes in their order.
pub(super) fn table(scenario: &Scenario, results: &Results) -> Table {
    let text = |words: &str| Cell::Text(words.to_owned());
    let row = |item: &str, value: Cell| vec![text(item), value];
    let mut rows = vec![
        row("Level", text(level_words(results.level))),
        // A run that goes on has not ended.
        row("Ended", results.ended.map_or(Cell::None, |ended| text(ended_words(ended)))),
        row("Length", Cell::Time(results.at.in_unit(scenario.unit))),
        // BPSim's seed is signed, so it reads as the person typed it. It is no quantity, and nothing may group its digits.
        row("Seed", text(&scenario.seed.cast_signed().to_string())),
        row("Time unit", text(unit_words(scenario.unit))),
    ];
    rows.extend(results.notes.iter().map(|note| row("Note", text(&note.words))));
    Table { name: TableName::Run, columns: vec![Column::Item, Column::Value], rows }
}

fn level_words(level: Level) -> &'static str {
    match level {
        Level::Validation => "Process validation",
        Level::Time => "Time analysis",
        Level::Resources => "Resource analysis",
    }
}

fn ended_words(ended: Ended) -> &'static str {
    match ended {
        Ended::Done => "When nothing was left to do",
        Ended::Duration => "At the duration",
        Ended::Stopped => "By Stop",
        Ended::Limit(Limit::Tokens) => "At the limit of tokens",
        Ended::Limit(Limit::Events) => "At the limit of steps",
        Ended::Limit(Limit::Time) => "At the limit of time",
    }
}

fn unit_words(unit: TimeUnit) -> &'static str {
    match unit {
        TimeUnit::Millisecond => "Milliseconds",
        TimeUnit::Second => "Seconds",
        TimeUnit::Minute => "Minutes",
        TimeUnit::Hour => "Hours",
        TimeUnit::Day => "Days",
        TimeUnit::Year => "Years",
    }
}
