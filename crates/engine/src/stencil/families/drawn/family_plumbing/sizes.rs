//! The dimension table of the drain, waste and vent parts, by the place of a nominal size in the whole list, and the
//! formulas that read it.
//!
//! The numbers stand here once, in inches. A formula reads a row by `INDEX` from a text made of it, each item with its unit; the sizes a listing
//! gives a master ([`super::figure`]) read the same numbers.

use crate::stencil::names;

/// How many nominal sizes the list has.
pub(super) const PLACES: usize = 7;

/// The nominal sizes of the US masters, in inches (NPS), and of the metric ones (DN).
pub(super) const US_NAMES: [&str; PLACES] = ["1-1/4", "1-1/2", "2", "3", "4", "6", "8"];
pub(super) const METRIC_NAMES: [&str; PLACES] = ["32", "40", "50", "80", "100", "150", "200"];

/// A size the maker has no part of. No master lists such a size, so no figure is measured by it.
const NONE: f64 = 0.0;

/// The rows, in inches, under the names that the specification gives them.
pub(super) const TABLE: [(&str, [f64; PLACES]); 24] = [
    ("D", [1.66, 1.9, 2.375, 3.5, 4.5, 6.625, 8.625]),
    ("W", [0.14, 0.145, 0.154, 0.216, 0.237, 0.28, 0.322]),
    ("S", [0.75, 0.71875, 0.7578125, 1.5, 1.75, 3.0, 4.0]),
    ("A90", [1.5625, 1.75, 2.3125, 3.0625, 3.875, 5.0, 6.0]),
    ("ALS", [NONE, 2.75, 3.25, 4.0625, 4.9375, 9.0, NONE]),
    ("AV", [NONE, 1.1875, 1.5, 1.875, 2.5, NONE, NONE]),
    ("A60", [NONE, 1.0, 1.3125, 1.6875, 2.0625, NONE, NONE]),
    ("A45", [1.0, 1.125, 1.5, 1.75, 2.1875, 2.0625, 2.0625]),
    ("A22", [NONE, 0.5, 0.6875, 0.8125, 1.0, 1.5, 1.5]),
    ("BST", [2.3125, 2.75, 3.6875, 4.875, 6.125, 8.5, 10.5]),
    ("ATT", [NONE, 1.9375, 2.25, 2.6875, 3.375, 4.0, 5.25]),
    ("BTT", [NONE, 2.375, 3.0, 3.875, 5.125, 8.0, 10.5]),
    ("AWY", [3.625, 4.0, 5.0, 6.625, 8.25, 10.1875, 14.125]),
    ("BWY", [1.0625, 1.125, 1.375, 1.625, 1.875, 1.75, 2.375]),
    ("CWY", [2.5625, 2.875, 3.625, 5.0, 6.375, 8.4375, 11.75]),
    ("ACO", [NONE, 3.9375, 5.125, 7.5625, 10.0, 11.46875, 14.59375]),
    ("BCO", [NONE, 3.5, 4.4375, 6.5, 8.5, 10.125, 14.125]),
    ("CCO", [NONE, 3.9375, 5.125, 7.5625, 10.0, 11.140625, 14.71875]),
    ("BCP", [1.625, 1.5625, 1.75, 3.1875, 3.75, 6.25, 8.25]),
    ("LCL", [0.9375, 0.90625, 1.03125, 1.65625, 1.125, 1.375, 1.875]),
    ("PLG", [0.75, 0.75, 0.75, 1.0, 1.0, 1.0, 1.0]),
    ("RTR", [NONE, 1.75, 2.5, 3.375, 4.25, NONE, NONE]),
    ("ATR", [NONE, 4.625, 6.59375, 8.9375, 11.203125, NONE, NONE]),
    ("BTR", [NONE, 3.859375, 4.75, 6.84375, 8.1875, NONE, NONE]),
];

/// The row `name` of the table; a row of nothing for a name it does not have.
const fn row(name: &str) -> [f64; PLACES] {
    let mut rows: &[(&str, [f64; PLACES])] = &TABLE;
    while let [(key, held), rest @ ..] = rows {
        if names::same(key.as_bytes(), name.as_bytes()) {
            return *held;
        }
        rows = rest;
    }
    [NONE; PLACES]
}

/// The dimension `name` at the size of the place `at`, in inches.
pub(super) const fn inches(name: &str, at: usize) -> f64 {
    let held = row(name);
    if at < PLACES { held[at] } else { NONE }
}

/// The formula of the dimension `name` at the size whose place the `User` row `place` holds, as long as the page's drop scale makes it.
pub(super) fn read(name: &str, place: &str) -> String {
    let items: Vec<String> = row(name).iter().map(|inches| format!("{inches} in")).collect();
    format!("INDEX(User.{place},\"{}\")*User.K", items.join(";"))
}
