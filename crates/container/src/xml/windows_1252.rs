//! A document that declares one of the names of Windows-1252, read as that, as browsers read each of them ([`ParseOptions::allow_legacy_encodings`](super::ParseOptions)).

use std::borrow::Cow;

use super::declared;
use crate::entity::windows_1252;

/// The names of the encoding, in lower case: the labels of the WHATWG encoding standard for it, `US-ASCII` and `ISO-8859-1` among them.
const NAMES: [&str; 17] = [
    "ansi_x3.4-1968",
    "ascii",
    "cp1252",
    "cp819",
    "csisolatin1",
    "ibm819",
    "iso-8859-1",
    "iso-ir-100",
    "iso8859-1",
    "iso88591",
    "iso_8859-1",
    "iso_8859-1:1987",
    "l1",
    "latin1",
    "us-ascii",
    "windows-1252",
    "x-cp1252",
];

/// Those of them that are names of ASCII itself.
const ASCII_NAMES: [&str; 3] = ["ansi_x3.4-1968", "ascii", "us-ascii"];

/// Whether `declared`, the encoding an XML declaration names, is one that is read as Windows-1252.
pub(super) fn is_a_name(declared: &str) -> bool {
    NAMES.iter().any(|name| declared.trim().eq_ignore_ascii_case(name))
}

/// Whether `declared` is a name of ASCII itself.
pub(super) fn is_a_name_of_ascii(declared: &str) -> bool {
    ASCII_NAMES.iter().any(|name| declared.trim().eq_ignore_ascii_case(name))
}

/// Whether the XML declaration at the start of `bytes` names it.
pub(super) fn is_declared(bytes: &[u8]) -> bool {
    declared::label(bytes).is_some_and(is_a_name)
}

/// How many bytes of UTF-8 the text of `bytes` is: three at the most for each byte.
pub(super) fn length(bytes: &[u8]) -> usize {
    bytes.iter().map(|byte| character(*byte).len_utf8()).fold(0, usize::saturating_add)
}

/// The text of `bytes`: the bytes themselves when they are ASCII, else a string made at the size it ends with.
pub(super) fn decode(bytes: &[u8]) -> Cow<'_, str> {
    if let Some(text) = bytes.is_ascii().then(|| std::str::from_utf8(bytes).ok()).flatten() {
        return Cow::Borrowed(text);
    }
    let mut text = String::with_capacity(length(bytes));
    text.extend(bytes.iter().map(|byte| character(*byte)));
    Cow::Owned(text)
}

/// The character of one byte: the table has the 32 that are no character of Latin-1 by their number.
fn character(byte: u8) -> char {
    match byte {
        0x80..=0x9F => windows_1252(u32::from(byte)),
        _ => char::from(byte),
    }
}
