//! The stamp of all the characters of a text.

use super::{Digest, Stamp};
use crate::parts::shape::{Text, TextPart};

/// The stamp of the characters of `text`, those that its fields show among them. **No row, no mark and no end of a part is in it**, so two texts that read alike stamp alike, however each is formatted. It is
/// the domain `text-characters`, the bytes of the characters with no length before a piece, and how many bytes those are.
pub fn stamp_characters(text: &Text) -> Stamp {
    let mut digest = Digest::new("text-characters");
    let mut bytes = 0u64;
    for part in &text.parts {
        if let TextPart::Chars(shown) | TextPart::Fld { text: shown, .. } = part {
            digest.raw(shown.as_bytes());
            bytes = bytes.saturating_add(u64::try_from(shown.len()).unwrap_or(u64::MAX));
        }
    }
    digest.bytes(&bytes.to_le_bytes());
    digest.finish()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/held/stamp/characters/tests.rs"]
mod tests;
