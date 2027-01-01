//! The words as they are made of the characters of a rich text document.

use super::super::words::Builder;

/// The words as they are made.
#[derive(Default)]
pub(super) struct Out {
    pub(super) words: Builder,
    /// A high surrogate of `\uN` waiting for its low one.
    high: Option<u16>,
    /// A byte above ASCII was in a code page this does not read.
    pub(super) unreadable: bool,
}

impl Out {
    pub(super) fn character(&mut self, c: char) -> Result<(), String> {
        self.high = None;
        self.words.push(c)
    }

    /// A UTF-16 unit of `\uN` → the character, once its two units are here.
    pub(super) fn unit(&mut self, unit: u16) -> Option<char> {
        match (self.high.take(), unit) {
            (_, 0xD800..=0xDBFF) => {
                self.high = Some(unit);
                None
            }
            (Some(high), 0xDC00..=0xDFFF) => Some(char::decode_utf16([high, unit]).next().and_then(Result::ok).unwrap_or('\u{FFFD}')),
            (_, unit) => Some(char::from_u32(u32::from(unit)).unwrap_or('\u{FFFD}')),
        }
    }
}
