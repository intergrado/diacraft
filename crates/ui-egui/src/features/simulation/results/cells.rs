//! The words of one cell of a table of results: as a person reads it best, and exactly.

use diacraft_engine::simulation::{Cell, TimeUnit};

use crate::features::simulation::status_words::grouped;

/// The units of time from the longest to the shortest, each with its symbol.
const UNITS: [(TimeUnit, &str); 6] = [
    (TimeUnit::Year, "y"),
    (TimeUnit::Day, "d"),
    (TimeUnit::Hour, "h"),
    (TimeUnit::Minute, "min"),
    (TimeUnit::Second, "s"),
    (TimeUnit::Millisecond, "ms"),
];

/// The most milliseconds that are told in parts: more than three thousand years.
const MOST_MILLISECONDS: f64 = 1.0e14;

/// What a cell shows: a time in the units a person reads best, such as "1 h 30 min", an amount of money with two decimals, a share as a percentage, and nothing for a cell
/// with nothing to tell. `unit` is the unit of the times of the table.
pub(super) fn shown(cell: &Cell, unit: TimeUnit) -> String {
    match cell {
        Cell::Text(words) => words.clone(),
        Cell::Count(count) => grouped(*count),
        Cell::Time(time) => duration(*time, unit),
        Cell::Money(amount) => money(*amount),
        Cell::Share(share) if share.is_finite() => format!("{:.1} %", share * 100.0),
        Cell::Share(_) | Cell::None => String::new(),
    }
}

/// The number of a time or of an amount of money with all that it holds and its unit. None where what is shown is exact.
pub(super) fn exact(cell: &Cell, unit: TimeUnit, currency: &str) -> Option<String> {
    match cell {
        Cell::Time(time) => Some(format!("{} {}", number(*time), symbol(unit))),
        Cell::Money(amount) => Some(format!("{} {currency}", number(*amount))),
        Cell::Text(_) | Cell::Count(_) | Cell::Share(_) | Cell::None => None,
    }
}

fn symbol(unit: TimeUnit) -> &'static str {
    UNITS.iter().find(|(other, _)| *other == unit).map_or("", |(_, symbol)| symbol)
}

fn milliseconds(unit: TimeUnit) -> u64 {
    unit.ticks() / TimeUnit::Millisecond.ticks()
}

/// `time`, a number of `unit`, in the longest unit that it holds and the next shorter one.
fn duration(time: f64, unit: TimeUnit) -> String {
    let all = (time * milliseconds(unit) as f64).round();
    if !(0.0..=MOST_MILLISECONDS).contains(&all) {
        return format!("{} {}", number(time), symbol(unit));
    }
    let all = all as u64;
    if all == 0 {
        return format!("0 {}", symbol(unit));
    }
    let longest = |all: u64| UNITS.iter().position(|(unit, _)| all >= milliseconds(*unit)).unwrap_or(UNITS.len() - 1);
    // Rounded to the shorter of the two units that are told, which can make one of the longer.
    let step = UNITS.get(longest(all) + 1).map_or(1, |(next, _)| milliseconds(*next));
    let rounded = all.saturating_add(step / 2) / step * step;
    let at = longest(rounded);
    let Some(&(first, first_symbol)) = UNITS.get(at) else { return String::new() };
    let (whole, rest) = (rounded / milliseconds(first), rounded % milliseconds(first));
    let told = format!("{} {first_symbol}", grouped(whole));
    match UNITS.get(at + 1) {
        Some(&(next, next_symbol)) if rest / milliseconds(next) > 0 => format!("{told} {} {next_symbol}", rest / milliseconds(next)),
        _ => told,
    }
}

/// `amount` with two decimals, its whole part with a comma after each three digits.
fn money(amount: f64) -> String {
    if !amount.is_finite() {
        return String::new();
    }
    let written = format!("{:.2}", amount.abs());
    let (whole, cents) = written.split_once('.').unwrap_or((&written, "00"));
    let sign = if amount < 0.0 && written != "0.00" { "-" } else { "" };
    format!("{sign}{}.{cents}", whole.parse::<u64>().map_or_else(|_| whole.to_owned(), grouped))
}

/// `value` with at most six decimals and no zero at the end of them.
pub(super) fn number(value: f64) -> String {
    let written = format!("{value:.6}");
    if !written.contains('.') {
        return written;
    }
    written.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/results/cells/tests.rs"]
mod tests;
