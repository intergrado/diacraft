//! One cell of a worksheet as XML: a text as an inline string, a number with the shortest digits that read back as it.

use std::borrow::Cow;

use diacraft_container::xml::{escape, xml_char};

use crate::{Error, MAX_FIELD_CHARS, loses_digits, xstring};

/// The longest a number is written without an exponent.
const PLAIN_DIGITS: usize = 24;

/// How many bytes a byte of a text takes in XML at the most (a `_` that is written `_x005F_`), rounded up.
const GROWTH: usize = 8;

/// What a cell's element takes besides its text, at the most.
const AROUND: usize = 128;

/// Where a cell is and how it is styled: its column's letters, its row's number and its `s` attribute, empty for the plain style.
pub(super) struct Place<'a> {
    pub column: &'a str,
    pub row: &'a str,
    pub style: &'a str,
}

/// Writes a text cell and says whether the text was cut.
pub(super) fn write_text(out: &mut Vec<u8>, place: &Place<'_>, raw: &str) -> Result<bool, Error> {
    let (text, cut) = kept(raw);
    let written = xstring::escaped(&text);
    out.try_reserve(written.len().saturating_mul(GROWTH).saturating_add(AROUND)).map_err(|_| Error::Limit("memory"))?;
    open(out, place);
    out.extend_from_slice(b" t=\"inlineStr\"><is><t");
    if written.starts_with(char::is_whitespace) || written.ends_with(char::is_whitespace) {
        out.extend_from_slice(b" xml:space=\"preserve\"");
    }
    out.push(b'>');
    escape::text(out, &written);
    out.extend_from_slice(b"</t></is></c>");
    Ok(cut)
}

/// Writes a number cell; nothing for a number that is not finite.
pub(super) fn write_number(out: &mut Vec<u8>, place: &Place<'_>, number: f64) -> Result<(), Error> {
    let Some(digits) = digits(number) else { return Ok(()) };
    out.try_reserve(digits.len().saturating_add(AROUND)).map_err(|_| Error::Limit("memory"))?;
    open(out, place);
    out.extend_from_slice(b"><v>");
    out.extend_from_slice(digits.as_bytes());
    out.extend_from_slice(b"</v></c>");
    Ok(())
}

/// The shortest digits that read back as `number`, or `None` for one that is not finite. A number whose plain digits read as an identifier ([`loses_digits`]) has an exponent, which says that it
/// is a number.
pub(super) fn digits(number: f64) -> Option<String> {
    if !number.is_finite() {
        return None;
    }
    let plain = number.to_string();
    if plain.len() <= PLAIN_DIGITS && !loses_digits(&plain) { Some(plain) } else { Some(format!("{number:e}")) }
}

/// `<c r="B7" s="2"`, without the closing of the tag.
fn open(out: &mut Vec<u8>, place: &Place<'_>) {
    out.extend_from_slice(b"<c r=\"");
    out.extend_from_slice(place.column.as_bytes());
    out.extend_from_slice(place.row.as_bytes());
    out.push(b'"');
    out.extend_from_slice(place.style.as_bytes());
}

/// The text a cell keeps of `raw`: the characters XML allows, at most [`MAX_FIELD_CHARS`] UTF-16 units of them, and whether any was cut off.
pub(super) fn kept(raw: &str) -> (Cow<'_, str>, bool) {
    // A text of at most that many bytes has at most that many units, so only a longer one is counted.
    if raw.len() <= MAX_FIELD_CHARS && raw.chars().all(xml_char) {
        return (Cow::Borrowed(raw), false);
    }
    let mut text = String::new();
    let mut left = MAX_FIELD_CHARS;
    for c in raw.chars().filter(|&c| xml_char(c)) {
        let Some(rest) = left.checked_sub(c.len_utf16()) else { return (Cow::Owned(text), true) };
        left = rest;
        text.push(c);
    }
    (Cow::Owned(text), false)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/data/src/book_write/cell/tests.rs"]
mod tests;
