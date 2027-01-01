//! A formula typed in a box for a number: a text that begins with an equals sign, `=MAX(1 in, 2 cm)`. It is worked out **once**, when the box is read, by the reader of the
//! ShapeSheet, and what it comes to is taken as if that number had been typed: `2` in the unit of the box, `2.5 in`, `90 deg`. The formula is not kept.
//!
//! It takes numbers and functions. One that names a cell (`=Height*2`) is refused in words, also in a pane whose shape has that cell.

use diacraft_engine::sheetview::{evaluate_alone, names_a_cell};
use diacraft_units::{Measure, Unit, parse_unit};
use serde_json::Value;

/// Whether `text` is a formula.
pub(super) fn is_formula(text: &str) -> bool {
    text.trim_start().starts_with('=')
}

/// What `formula`, with the marks of the engine, comes to, as a number a person types, or the words that refuse it.
pub(super) fn worked_out(formula: &str) -> Result<String, String> {
    if names_a_cell(formula) {
        return Err("A formula in this box takes numbers and functions, and no name of a cell.".to_owned());
    }
    number_of(&evaluate_alone(formula))
}

/// The number that `answer`, an answer of `sheet.evaluate`, gives, or the words that refuse it.
fn number_of(answer: &Value) -> Result<String, String> {
    if let Some(fault) = answer["parse_error"]["words"].as_str() {
        return Err(format!("The formula cannot be read: {fault}."));
    }
    if let Some(error) = answer["error"].as_str() {
        return Err(format!("The formula gives {error}."));
    }
    if answer["worked_out"] != true {
        return Err("DiaCraft cannot work out this formula.".to_owned());
    }
    answer["value"].as_f64().and_then(|number| typed_text(number, answer["unit"].as_str())).ok_or_else(|| "The formula gives no number.".to_owned())
}

/// `number` in the unit of the code `unit` as a person types it, in that unit where a word says it. `None` for a unit that is none of a length, an angle or a time.
fn typed_text(number: f64, unit: Option<&str>) -> Option<String> {
    let Some(code) = unit else { return Some(number.to_string()) };
    let unit = parse_unit(code)?;
    let base = unit.to_internal(number);
    let implicit = matches!(unit, Unit::DrawingDefault | Unit::PageDefault | Unit::TypeDefault | Unit::AngleDefault | Unit::DurationDefault);
    let has_a_word = !implicit && unit.code().bytes().all(|b| b.is_ascii_alphabetic());
    match unit.measure() {
        Measure::Length | Measure::Angle | Measure::Duration if has_a_word => Some(format!("{number} {}", unit.code().to_ascii_lowercase())),
        Measure::Length => Some(format!("{base} in")),
        Measure::Angle => Some(format!("{} deg", Unit::Degree.from_internal(base))),
        Measure::Duration => Some(format!("{base} ed")),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/measure/formula/tests.rs"]
mod tests;
