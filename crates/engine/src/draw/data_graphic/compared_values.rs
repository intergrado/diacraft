//! The values a data field holds as a rule of an icon set and a row of Color by Value compare them (`docs/commands/data.md`), the same for Edit Item and for the
//! gallery's tiles, and the order a new table lists them in.

use diacraft_calc::parse_decimal;

use crate::draw::shapedata::Kind;
use crate::schedule::dates;
use crate::stencil::number_text;

/// What a row compares of one value of a field of `kind`: the day of a date, `TRUE` or `FALSE` of a truth, the number of a percentage times 100 (50 for a sheet that holds 0.5, with
/// no trailing zeros), and any other value as the sheet holds it.
pub(super) fn compared(kind: Kind, value: &str, shown: &str, percent: bool) -> String {
    match kind {
        Kind::Boolean => shown.to_owned(),
        Kind::Date => dates::parse(value).map_or_else(|| value.to_owned(), dates::iso),
        Kind::Number | Kind::Currency if percent => parse_decimal(value).map_or_else(|| value.to_owned(), |share| number_text(share * 100.0)),
        _ => value.to_owned(),
    }
}

/// The values in the order a new Color by Value item lists its rows: ascending, numbers by value before the other values, which stand alphabetically with letter case not told apart.
pub fn ascending(mut values: Vec<String>) -> Vec<String> {
    values.sort_by(|a, b| match (parse_decimal(a), parse_decimal(b)) {
        (Some(x), Some(y)) => x.total_cmp(&y).then_with(|| a.cmp(b)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)),
    });
    values
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/compared_values/tests.rs"]
mod tests;
