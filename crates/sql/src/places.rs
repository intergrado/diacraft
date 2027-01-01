//! The lines and characters that places in a text are at.

/// The line and the character of each byte of `offsets`, both from 1. The offsets go up, and the text is gone over once.
pub(crate) fn places(text: &str, offsets: impl IntoIterator<Item = usize>) -> Vec<(usize, usize)> {
    let mut bytes = text.bytes().enumerate().peekable();
    let (mut line, mut column) = (1_usize, 1_usize);
    let mut places = Vec::new();
    for offset in offsets {
        while let Some((_, byte)) = bytes.next_if(|(at, _)| *at < offset) {
            let ends = byte == b'\n' || (byte == b'\r' && bytes.peek().is_none_or(|(_, next)| *next != b'\n'));
            if ends {
                line = line.saturating_add(1);
                column = 1;
            } else if byte & 0xC0 != 0x80 {
                column = column.saturating_add(1);
            }
        }
        places.push((line, column));
    }
    places
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sql/src/places/tests.rs"]
mod tests;
