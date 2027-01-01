//! The units of time by BPSim's words, and what a number in one is in another.

use diacraft_sim::TimeUnit;

use crate::number::exact;

/// Every unit.
const UNITS: [TimeUnit; 6] = [TimeUnit::Year, TimeUnit::Day, TimeUnit::Hour, TimeUnit::Minute, TimeUnit::Second, TimeUnit::Millisecond];

/// The unit called `word`.
pub fn read(word: &str) -> Option<TimeUnit> {
    let word = crate::number::trimmed(word);
    UNITS.into_iter().find(|unit| write(*unit) == word)
}

/// The word for `unit`.
pub fn write(unit: TimeUnit) -> &'static str {
    match unit {
        TimeUnit::Year => "year",
        TimeUnit::Day => "day",
        TimeUnit::Hour => "hour",
        TimeUnit::Minute => "min",
        TimeUnit::Second => "s",
        TimeUnit::Millisecond => "ms",
    }
}

/// `number` of the unit `from` as a number of the unit `to`. Each unit is a whole number of every shorter one, so it takes one step and one rounding.
pub(crate) fn converted(number: f64, from: TimeUnit, to: TimeUnit) -> f64 {
    let (from, to) = (from.ticks(), to.ticks());
    if from >= to { number * exact(from / to) } else { number / exact(to / from) }
}

/// A cost of `cost` for each `from` as a cost for each `to`.
pub(crate) fn cost_for_each(cost: f64, from: TimeUnit, to: TimeUnit) -> f64 {
    converted(cost, to, from)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/unit/tests.rs"]
mod tests;
