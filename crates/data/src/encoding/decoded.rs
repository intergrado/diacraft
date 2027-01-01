//! What a text file decodes to.

use std::borrow::Cow;

use super::Encoding;

/// The text of a file, whatever its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decoded<'a> {
    /// The text, without the byte order mark of its encoding. U+FFFD stands where the bytes are not valid.
    pub text: Cow<'a, str>,
    pub encoding: Encoding,
    /// Whether the encoding is Windows-1252 for want of any other: the bytes have no byte order mark and are not UTF-8.
    pub guessed: bool,
    /// The places that are not valid in the encoding.
    pub invalid: usize,
    /// Where in `text` the first of those places are, in bytes, at most [`Decoded::PLACES_KEPT`].
    pub invalid_at: Vec<usize>,
}

impl Decoded<'_> {
    /// Most places kept of those that are not valid.
    pub const PLACES_KEPT: usize = 32;
}
