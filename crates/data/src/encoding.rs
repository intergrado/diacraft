//! The encodings a text file is read with.

mod decoded;

pub use decoded::Decoded;

use std::borrow::Cow;

use crate::{BYTE_ORDER_MARK, Error, MAX_TABLE_TEXT_BYTES};

pub(crate) const UTF16_LITTLE: [u8; 2] = [0xff, 0xfe];
const UTF16_BIG: [u8; 2] = [0xfe, 0xff];

/// Bytes `80` to `9F` of Windows-1252, as the index of the WHATWG Encoding Standard reads them. The five the code page leaves unassigned (`81`, `8D`, `8F`, `90`, `9D`) read as
/// the control character of the same number. Every other byte is the character of its own number.
const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}', //
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}', //
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}', //
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

/// The encoding of a delimited text file. A data set keeps the one it was read with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    /// In the byte order its mark says; little-endian without one.
    Utf16,
    /// The Western-language code page of Windows, which a spreadsheet's plain "CSV" save uses there.
    Windows1252,
}

impl Encoding {
    pub const ALL: [Self; 3] = [Self::Utf8, Self::Utf16, Self::Windows1252];

    /// The name a command takes and a data set keeps.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Utf16 => "utf-16",
            Self::Windows1252 => "windows-1252",
        }
    }

    /// The encoding of a [`Encoding::name`], in any case.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.name().eq_ignore_ascii_case(name))
    }

    /// The words a text page shows for the encoding.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf16 => "UTF-16",
            Self::Windows1252 => "Western (Windows-1252)",
        }
    }
}

/// The text of `bytes` in the `chosen` encoding, or in the one the bytes say: the one of a byte order mark, else UTF-8 when the bytes are valid UTF-8, else Windows-1252.
///
/// Bytes that are not valid in the encoding are counted and read as U+FFFD: a sequence cut short or a byte that starts none in UTF-8, half a pair or an odd last byte in UTF-16.
///
/// # Errors
/// The text is longer than `limit` bytes, or there is no memory for it. It is measured before its memory is taken.
pub fn decode_text(bytes: &[u8], chosen: Option<Encoding>, limit: usize) -> Result<Decoded<'_>, Error> {
    let encoding = chosen.unwrap_or_else(|| detect(bytes));
    let mut decoded = Decoded {
        text: Cow::Borrowed(""),
        encoding,
        guessed: chosen.is_none() && encoding == Encoding::Windows1252,
        invalid: 0,
        invalid_at: Vec::new(),
    };
    decoded.text = match encoding {
        Encoding::Utf8 => {
            let body = bytes.strip_prefix(&BYTE_ORDER_MARK).unwrap_or(bytes);
            match std::str::from_utf8(body) {
                Ok(text) if text.len() > limit => return Err(Error::Limit("decoded text bytes")),
                Ok(text) => Cow::Borrowed(text),
                Err(_) => Cow::Owned(collect(utf8(body), limit, &mut decoded)?),
            }
        }
        Encoding::Utf16 => Cow::Owned(collect(utf16(bytes), limit, &mut decoded)?),
        Encoding::Windows1252 => Cow::Owned(windows_1252(bytes, limit)?),
    };
    Ok(decoded)
}

/// The text of a table's `bytes` in the `chosen` encoding, and which one it was, as [`decode_text`] tells it. A table with a place that is not valid is refused: a wrong character in
/// it would be a wrong value.
pub(crate) fn decode(bytes: &[u8], chosen: Option<Encoding>) -> Result<(Cow<'_, str>, Encoding), Error> {
    let decoded = decode_text(bytes, chosen, MAX_TABLE_TEXT_BYTES)?;
    match decoded.encoding {
        _ if decoded.invalid == 0 => Ok((decoded.text, decoded.encoding)),
        Encoding::Utf16 if !bytes.len().is_multiple_of(2) => Err(Error::Invalid("incomplete UTF-16 code unit")),
        Encoding::Utf16 => Err(Error::Invalid("invalid UTF-16 text")),
        Encoding::Utf8 | Encoding::Windows1252 => Err(Error::Invalid("the file is not UTF-8 text")),
    }
}

fn detect(bytes: &[u8]) -> Encoding {
    if bytes.starts_with(&UTF16_LITTLE) || bytes.starts_with(&UTF16_BIG) {
        Encoding::Utf16
    } else if bytes.starts_with(&BYTE_ORDER_MARK) || std::str::from_utf8(bytes).is_ok() {
        // A file that says it is UTF-8 and is not is refused, not read as something else.
        Encoding::Utf8
    } else {
        Encoding::Windows1252
    }
}

/// The characters of `body`, `None` for each sequence that is not valid UTF-8.
fn utf8(body: &[u8]) -> impl Iterator<Item = Option<char>> + Clone {
    body.utf8_chunks().flat_map(|chunk| chunk.valid().chars().map(Some).chain((!chunk.invalid().is_empty()).then_some(None)))
}

/// The characters of `bytes`, `None` for half a pair and for an odd last byte.
fn utf16(bytes: &[u8]) -> impl Iterator<Item = Option<char>> + Clone {
    let little = !bytes.starts_with(&UTF16_BIG);
    let body = bytes.strip_prefix(&UTF16_LITTLE).or_else(|| bytes.strip_prefix(&UTF16_BIG)).unwrap_or(bytes);
    let (units, remainder) = body.as_chunks::<2>();
    let units = units.iter().map(move |&pair| if little { u16::from_le_bytes(pair) } else { u16::from_be_bytes(pair) });
    char::decode_utf16(units).map(Result::ok).chain((!remainder.is_empty()).then_some(None))
}

/// The text of `chars`, U+FFFD for each `None`, which `decoded` counts.
fn collect(chars: impl Iterator<Item = Option<char>> + Clone, limit: usize, decoded: &mut Decoded<'_>) -> Result<String, Error> {
    let read = chars.clone().map(|ch| ch.unwrap_or(char::REPLACEMENT_CHARACTER));
    let mut text = with_room(read.map(char::len_utf8), limit)?;
    for ch in chars {
        if ch.is_none() {
            decoded.invalid = decoded.invalid.saturating_add(1);
            if decoded.invalid_at.len() < Decoded::PLACES_KEPT {
                decoded.invalid_at.push(text.len());
            }
        }
        text.push(ch.unwrap_or(char::REPLACEMENT_CHARACTER));
    }
    Ok(text)
}

fn windows_1252(bytes: &[u8], limit: usize) -> Result<String, Error> {
    let chars = bytes.iter().map(|&byte| {
        let high = byte.checked_sub(0x80).and_then(|i| WINDOWS_1252_HIGH.get(usize::from(i)));
        high.copied().unwrap_or_else(|| char::from(byte))
    });
    let mut text = with_room(chars.clone().map(char::len_utf8), limit)?;
    chars.for_each(|ch| text.push(ch));
    Ok(text)
}

/// An empty text with room for characters of these `lengths` in bytes, which may be `limit` together.
fn with_room(mut lengths: impl Iterator<Item = usize>, limit: usize) -> Result<String, Error> {
    let too_long = Error::Limit("decoded text bytes");
    let Some(length) = lengths.try_fold(0_usize, |sum, length| sum.checked_add(length).filter(|sum| *sum <= limit)) else { return Err(too_long) };
    let mut text = String::new();
    text.try_reserve_exact(length).map_err(|_| too_long)?;
    Ok(text)
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/data/src/encoding/kani_proofs.rs"]
mod kani_proofs;
