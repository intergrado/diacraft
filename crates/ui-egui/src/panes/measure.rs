//! What the number fields of the window take and show: lengths with units, angles, and the arithmetic between them, with the decimal mark of the person's region.
//!
//! The rules of units and their tests are the engine's (`diacraft_engine::lengths`), which writes and reads the point. **The window writes and reads its numbers through these
//! functions and not through the engine's**: they put the person's mark on what is shown and take it from what is typed (`window/i18n/numbers.rs`). A text that
//! goes to a program or into a file takes the point: [`universal`] of the text, or the engine's own function.

mod formula;

pub use diacraft_engine::lengths::MAX_CHARS;

pub(crate) use crate::window::i18n::numbers::{regional, universal};

use std::borrow::Cow;

use diacraft_engine::lengths;
use diacraft_units::Unit;
use egui::DragValue;

/// `field` with its number shown and read as the other fields have theirs: egui's own way knows the point alone. Blanks in what is typed count for nothing, as in egui's.
pub(crate) fn drag_value(field: DragValue<'_>) -> DragValue<'_> {
    field
        .custom_formatter(|n, decimals| regional(egui::emath::format_with_decimals_in_range(n, decimals)))
        .custom_parser(|typed| read_number(&typed.replace(char::is_whitespace, "")))
}

/// What was typed in a field with the marks of the engine, and with what a formula comes to in its place (`formula.rs`).
fn typed(text: &str) -> Result<Cow<'_, str>, String> {
    let text = universal(text);
    if formula::is_formula(&text) { formula::worked_out(&text).map(Cow::Owned) } else { Ok(text) }
}

/// The number typed in a field that takes no unit, with either mark: a finite one.
pub(crate) fn read_number(text: &str) -> Option<f64> {
    typed(text).ok()?.trim().parse::<f64>().ok().filter(|number| number.is_finite())
}

/// A length typed in a field, in inches; a plain number is in `unit`, the unit the field shows.
pub fn parse_length(text: &str, unit: Unit) -> Result<f64, String> {
    lengths::parse_length(&typed(text)?, unit)
}

/// [`parse_length`] with the unit it is typed in, which its cell is given; `None` for a number with no unit.
pub fn read_length(text: &str, unit: Unit) -> Result<(f64, Option<Unit>), String> {
    lengths::read_length(&typed(text)?, unit)
}

/// An angle typed in a field, in degrees.
pub fn parse_angle(text: &str) -> Result<f64, String> {
    lengths::parse_angle(&typed(text)?)
}

/// A number the way a field shows it: at most four places, no trailing zeros.
pub fn number_text(n: f64) -> String {
    regional(lengths::number_text(n))
}

/// A length in inches as a field shows it, in `unit`: `2.5 in`, `3 ft. 6 in.`.
pub fn length_text(inches: f64, unit: Unit) -> String {
    regional(lengths::length_text(inches, unit))
}

/// An angle in degrees as a field shows it, kept from 0 up to 360: `90 deg`.
pub fn angle_text(degrees: f64) -> String {
    regional(lengths::angle_text(degrees))
}
