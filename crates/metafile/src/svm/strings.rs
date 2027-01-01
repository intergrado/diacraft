//! The strings of a StarView metafile: names, the texts whose form the font's character set says, and wide texts.

use super::cursor::Cursor;
use crate::charset::Charset;

/// The character set of a text stored as UTF-16.
const WIDE: u16 = 0xFFFF;
/// The character set of UTF-8.
const UTF_8: u16 = 76;

/// A name: a 16-bit count and bytes, read as UTF-8, and as Windows-1252 when it is not.
pub(super) fn name(c: &mut Cursor) -> Option<String> {
    let n = usize::from(c.u16()?);
    let bytes = c.take(n)?;
    Some(match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => windows_1252(bytes),
    })
}

/// A text in the form the character set of the last font says, as UTF-16 units.
pub(super) fn text(c: &mut Cursor, charset: u16) -> Option<Vec<u16>> {
    if charset == WIDE {
        let n = usize::try_from(c.u32()?).ok()?;
        return units(c, n);
    }
    let n = usize::from(c.u16()?);
    let bytes = c.take(n)?;
    let text = if charset == UTF_8 { String::from_utf8_lossy(bytes).into_owned() } else { windows_1252(bytes) };
    Some(text.encode_utf16().collect())
}

/// A wide text: a 16-bit count and UTF-16 units.
pub(super) fn wide(c: &mut Cursor) -> Option<Vec<u16>> {
    let n = usize::from(c.u16()?);
    units(c, n)
}

fn units(c: &mut Cursor, n: usize) -> Option<Vec<u16>> {
    let bytes = c.take(c.counted(n, 2)?.checked_mul(2)?)?;
    Some(bytes.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect())
}

/// Bytes of Windows-1252 as characters, read by the table of an ANSI font.
fn windows_1252(bytes: &[u8]) -> String {
    Charset::of(0).decode(bytes).into_iter().map(|(c, _)| c).collect()
}
