//! The keys of a data set whose long identifiers an earlier version rounded: it kept every value of a number column as a 64-bit float, so that `12345678901234567` was held as
//! `12345678901234568`. The file has the digits, and its row must still be the row that shapes are linked to.

use std::collections::HashMap;

use diacraft_data::loses_digits;
use diacraft_doc::data_sets::{DataSet, Key, KeyValue};

/// The keys `old` of rows of `set`, each as the file has it now, whose rows have the keys `new`; both are in the order of the file.
///
/// Rows that were rounded to one key are the rows of the file that round to it, in their order, when there are as many of them and the set holds only the rounded form. In any other case, and
/// for every key that was not rounded, a key is as it was.
pub(super) fn as_the_file_has_them(set: &DataSet, mut old: Vec<Vec<KeyValue>>, new: &[&[KeyValue]]) -> Vec<Vec<KeyValue>> {
    let Key::Columns(named) = set.key() else { return old };
    let numeric: Vec<bool> = named.iter().map(|identity| set.column(identity).is_some_and(|column| column.kind.is_numeric())).collect();
    let mut in_file: HashMap<Vec<KeyValue>, Vec<&[KeyValue]>> = HashMap::new();
    for key in new {
        if let Some(rounded) = rounded(key, &numeric) {
            in_file.entry(rounded).or_default().push(key);
        }
    }
    // The places in `old` of the rows with each rounded key; `None` when the set has the digits of one of them.
    let mut in_set: HashMap<Vec<KeyValue>, Option<Vec<usize>>> = HashMap::new();
    for (at, key) in old.iter().enumerate() {
        let Some(rounded) = rounded(key, &numeric).filter(|rounded| in_file.contains_key(rounded)) else { continue };
        let is_rounded = rounded == *key;
        let places = in_set.entry(rounded).or_insert_with(|| Some(Vec::new()));
        match places {
            Some(places) if is_rounded => places.push(at),
            _ => *places = None,
        }
    }
    for (key, places) in in_set {
        let (Some(places), Some(rows)) = (places, in_file.get(&key)) else { continue };
        if places.len() == rows.len() {
            for (at, row) in places.into_iter().zip(rows) {
                if let Some(held) = old.get_mut(at) {
                    *held = row.to_vec();
                }
            }
        }
    }
    old
}

/// `key` as an earlier version held it, with each long identifier of a number column (`numeric`) as its float; `None` for a key that has none.
fn rounded(key: &[KeyValue], numeric: &[bool]) -> Option<Vec<KeyValue>> {
    let mut any = false;
    let held = key
        .iter()
        .zip(numeric)
        .map(|(value, numeric)| {
            let float = match value {
                KeyValue::Number(bits) if *numeric => Some(f64::from_bits(*bits)),
                KeyValue::Text(text) if *numeric => text.parse::<f64>().ok(),
                _ => None,
            };
            match float.filter(|float| float.is_finite() && loses_digits(&float.to_string())) {
                Some(float) => {
                    any = true;
                    KeyValue::Number(float.to_bits())
                }
                None => value.clone(),
            }
        })
        .collect();
    any.then_some(held)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/import/data_refresh/rounded_keys/tests.rs"]
mod tests;
