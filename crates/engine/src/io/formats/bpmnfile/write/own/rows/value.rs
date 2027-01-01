//! A field's value as the file says it: a plain text with its unit beside it. A formula goes out as its result.

use diacraft_calc::{Value as Calc, decode, format_number, parse_decimal, serial_to_iso};
use diacraft_units::Unit;

use crate::draw::shapedata::{Field, Kind};

/// The value of `field` and the unit that goes with it. A value that is none of its type is its cell's text.
pub(super) fn plain(field: &Field) -> (String, Option<String>) {
    let (text, unit) = (field.value.as_str(), field.unit.as_deref());
    if text.is_empty() || is_unset_date(field.kind, text, unit) {
        return (String::new(), None);
    }
    match field.kind {
        Kind::String | Kind::FixedList | Kind::VariableList => (text.to_owned(), None),
        Kind::Boolean => (truth_word(text), None),
        Kind::Number => number(text, unit),
        Kind::Duration => duration(text, unit),
        Kind::Currency => currency(text, unit),
        Kind::Date => (date(text, unit), None),
    }
}

/// `true` or `false` for a truth value in a cell, which holds it as `1` or `0` or as a word; any other text as it is.
pub(super) fn truth_word(text: &str) -> String {
    let said = match text.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" => Some(true),
        "false" | "no" | "off" => Some(false),
        other => parse_decimal(other).map(|number| number != 0.0),
    };
    said.map_or_else(|| text.to_owned(), |is_so| if is_so { "true" } else { "false" }.to_owned())
}

/// A date never set is the plain 0 with no unit.
fn is_unset_date(kind: Kind, text: &str, unit: Option<&str>) -> bool {
    kind == Kind::Date && unit.is_none_or(|unit| unit.trim().is_empty()) && parse_decimal(text.trim()) == Some(0.0)
}

/// A number in its own unit, with the unit. A number with no unit, and one that is no length, angle or time, is its text.
fn number(text: &str, unit: Option<&str>) -> (String, Option<String>) {
    match decode(text, unit, None) {
        Calc::Number(quantity) if quantity.unit != Unit::Unitless && !quantity.is_multidimensional() => {
            (format_number(quantity.shown()), Some(quantity.unit.code().to_owned()))
        }
        _ => (text.to_owned(), None),
    }
}

/// A duration in days, with the unit it was typed in.
fn duration(text: &str, unit: Option<&str>) -> (String, Option<String>) {
    match decode(text, unit, None) {
        Calc::Number(quantity) if quantity.unit != Unit::Unitless => {
            let days = if parse_decimal(text).is_some() { text.to_owned() } else { format_number(quantity.stored) };
            (days, Some(quantity.unit.code().to_owned()))
        }
        _ => (text.to_owned(), None),
    }
}

/// An amount, with the code of its currency as the unit.
fn currency(text: &str, unit: Option<&str>) -> (String, Option<String>) {
    match decode(text, unit.or(Some("CY")), None) {
        Calc::Currency { amount, currency } => {
            let code = currency.map(|currency| currency.code).filter(|code| *code != "SYS");
            (format_number(amount), code.map(str::to_owned))
        }
        _ => (text.to_owned(), None),
    }
}

/// A date as `YYYY-MM-DDThh:mm:ss`.
fn date(text: &str, unit: Option<&str>) -> String {
    match decode(text, unit.or(Some("DATE")), None) {
        Calc::Number(quantity) if quantity.unit == Unit::Date => serial_to_iso(quantity.stored).unwrap_or_else(|| text.to_owned()),
        _ => text.to_owned(),
    }
}
