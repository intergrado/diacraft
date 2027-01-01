//! A key column's value as keys compare it (project rule): text with case, numbers as numbers.

use super::{Cell, ColumnType};

/// From here on two whole numbers can read as one 64-bit float, 2^53.
const SHARED_FROM: f64 = 9_007_199_254_740_992.0;

/// A key column's value as keys compare it (project rule): text with case, numbers as numbers, and a number that its float does not give back by its digits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum KeyValue {
    Blank,
    /// The bits of the 64-bit float a number column's text reads as, `-0` the same as `0`.
    Number(u64),
    Text(Box<str>),
}

impl KeyValue {
    /// The value `cell` of a column of type `kind` as a key compares it: what an import asks to find a column whose values are all different.
    pub fn of(kind: ColumnType, cell: &Cell) -> KeyValue {
        let Some(text) = cell else { return KeyValue::Blank };
        if kind.is_numeric()
            && let Ok(number) = text.trim().parse::<f64>()
            && number.is_finite()
        {
            // An identifier such as 9007199254740993 must not be another row's 9007199254740992. A number with an exponent is a measure.
            if number.abs() >= SHARED_FROM && !text.contains(['e', 'E']) && number.to_string() != text.trim() {
                return KeyValue::Text(text.trim().into());
            }
            // `-0.0 == 0.0`, and only their bits differ.
            return KeyValue::Number(if number == 0.0 { 0 } else { number.to_bits() });
        }
        KeyValue::Text(text.clone())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/data/data_sets/key_value/tests.rs"]
mod tests;
