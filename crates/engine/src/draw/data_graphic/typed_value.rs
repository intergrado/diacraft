//! A value typed in a rule of an icon set or in a row of Color by Value, read as what it is compared with (`docs/commands/data.md`
//! "Data graphics on shapes").

use super::icon_rule::{self, Side};
use super::icon_set::Basis;
use crate::schedule::dates;
use crate::stencil::number_text;

/// What a typed value is compared as.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum TypedValue {
    /// A number, as a formula writes it.
    Number(String),
    /// A date: its serial.
    Day(f64),
}

/// `text` as what it is compared with on a field of `basis`; `None` for a text. A plain number literal ([`icon_rule::literal`]) stays as typed on every field. A date is read on a date field, and
/// a percentage on a number field and for an expression's value.
pub(super) fn typed_value(text: &str, basis: &Basis) -> Option<TypedValue> {
    if icon_rule::literal(text).is_some() {
        return Some(TypedValue::Number(text.to_owned()));
    }
    match basis.side {
        Side::Date => dates::parse(text).map(|date| TypedValue::Day(dates::serial(date))),
        Side::Number | Side::Dynamic => percentage(text, basis.percent).map(TypedValue::Number),
        Side::Text => None,
    }
}

/// The number of a percentage, `50%` or `50 %`: on a field shown as a percentage the number itself, as the field's value is compared times 100, else a hundredth of it.
fn percentage(text: &str, percent_field: bool) -> Option<String> {
    let number = text.strip_suffix('%')?;
    let number = number.strip_suffix(' ').unwrap_or(number);
    let value = icon_rule::literal(number)?;
    Some(if percent_field { number.to_owned() } else { number_text(value / 100.0) })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/typed_value/tests.rs"]
mod tests;
