//! The names of the months in the window's language, for the dates that the window writes itself.

use diacraft_i18n::{filled, n_, text, tl};
use jiff::civil::Date;

/// The months in order, as English names them.
pub(crate) const MONTHS: [&str; 12] = [
    n_!("January"),
    n_!("February"),
    n_!("March"),
    n_!("April"),
    n_!("May"),
    n_!("June"),
    n_!("July"),
    n_!("August"),
    n_!("September"),
    n_!("October"),
    n_!("November"),
    n_!("December"),
];

/// The name of the month `month` (1 to 12) in the window's language; empty for a number that is no month.
pub(crate) fn month_name(month: i8) -> &'static str {
    usize::try_from(month).ok().and_then(|n| n.checked_sub(1)).and_then(|at| MONTHS.get(at)).map_or("", |name| text(name))
}

/// The month and the year of `date`, as the head of a calendar says them: `March 2026`.
pub(crate) fn month_and_year(date: Date) -> String {
    // i18n: The head of a calendar: a month and a year, as "March 2026". {month} is the name of the month.
    filled(tl!("{month} {year}"), &[("month", month_name(date.month())), ("year", &date.year().to_string())])
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/i18n/months/tests.rs"]
mod tests;
