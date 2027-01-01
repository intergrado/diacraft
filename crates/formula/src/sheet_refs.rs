//! Where the number of a `Sheet.<id>` qualifier sits in a formula's text, for a program that gives shapes other numbers.
//!
//! A formula names a shape of its own page or master by `Sheet.<id>!` before a reference or a call. The program that numbers shapes again, a copy or
//! a writer, replaces those digits and keeps every other byte of the formula: [`crate::qualifier_chains`] gives the qualifiers, [`sheet_id`] tells which of them holds a number, and
//! [`rename_sheets`] does it.

use crate::{PathQualifier, qualifier_chains};

/// Whether the text can hold a `Sheet.<id>!`: a `!` and the word "sheet" in any case. Only such a formula need be given to the parser.
#[must_use]
pub fn may_name_a_sheet(source: &str) -> bool {
    source.contains('!') && source.as_bytes().windows(b"sheet".len()).any(|word| word.eq_ignore_ascii_case(b"sheet"))
}

/// The `ID` of a qualifier `Sheet.<id>`, with where its digits sit in `source`, the text it was read from: the word "Sheet" in any case, then the
/// digits of an `ID`, with any zeros before them, neither with a row number. `None` for any other qualifier.
#[must_use]
pub fn sheet_id(source: &str, qualifier: &PathQualifier) -> Option<(usize, usize, u32)> {
    let ([word, number], [_, place]) = (qualifier.path.as_slice(), qualifier.segments.as_slice()) else { return None };
    let digits: &str = &number.name;
    if !word.name.eq_ignore_ascii_case("sheet") || word.index.is_some() || number.index.is_some() {
        return None;
    }
    let id = digits_value(digits.as_bytes())?;
    // A quoted name holds its digits one byte in.
    let start = place.name.start + usize::from(source.get(place.name.clone())?.starts_with('\''));
    Some((start, start + digits.len(), id))
}

/// The `Sheet.<id>!` references in a formula that name a shape of the page or master the formula is on, before a cell and before a call alike, in the order of the text: where the digits
/// start and end, and the `ID`. Only the first qualifier of a chain does: one after another qualifier is read on the sheet that one names. Not the ones in a string or a quoted name, and none
/// for a formula that does not parse.
#[must_use]
pub fn sheet_refs(source: &str) -> Vec<(usize, usize, u32)> {
    if !may_name_a_sheet(source) {
        return Vec::new();
    }
    qualifier_chains(source).unwrap_or_default().iter().filter_map(|chain| sheet_id(source, chain.first()?.as_ref()?)).collect()
}

/// The formula `source` with each `Sheet.<id>!` ([`sheet_refs`]) naming the `ID` that `stands` gives for `<id>`. One it gives none for is kept, as is every other byte. `None` when it gives none
/// at all.
#[must_use]
pub fn rename_sheets(source: &str, stands: impl Fn(u32) -> Option<u32>) -> Option<String> {
    let mut out = String::new();
    let mut copied = 0_usize;
    for (start, end, id) in sheet_refs(source) {
        let (Some(id), Some(before)) = (stands(id), source.get(copied..start)) else { continue };
        out.push_str(before);
        out.push_str(&id.to_string());
        copied = end;
    }
    if copied == 0 {
        return None;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}

/// The value of a text of ASCII digits: `None` for no digits, a byte that is no digit, and a number that does not fit a `u32`. Leading zeros are allowed. No
/// wrap: every step is checked.
#[must_use]
pub fn digits_value(digits: &[u8]) -> Option<u32> {
    if digits.is_empty() {
        return None;
    }
    let mut value: u32 = 0;
    for byte in digits {
        let digit = byte.checked_sub(b'0').filter(|d| *d <= 9)?;
        value = value.checked_mul(10)?.checked_add(u32::from(digit))?;
    }
    Some(value)
}
