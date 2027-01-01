//! The rows of a BMP as run lengths: RLE8 for 8 bits a pixel, RLE4 for 4.

use std::io::{self, Write};

use crate::write::png::pack;

/// The most pixels of one run, or of one literal: a count is one byte.
const MOST: usize = 255;

/// Writes the palette `numbers` of rows `width` wide as run lengths, the bottom row first, one row at a time. Each row ends with 0
/// and 0, the picture with 0 and 1.
pub(super) fn encode(numbers: &[u8], width: usize, depth: u8, out: &mut impl Write) -> io::Result<()> {
    let mut codes = Vec::new();
    for row in numbers.chunks_exact(width.max(1)).rev() {
        codes.clear();
        encode_row(row, depth, &mut codes);
        codes.extend([0, 0]);
        out.write_all(&codes)?;
    }
    out.write_all(&[0, 1])
}

/// One row: a run for two or more equal pixels, else the pixels up to the next two equal ones.
fn encode_row(row: &[u8], depth: u8, out: &mut Vec<u8>) {
    let mut rest = row;
    while let Some(&first) = rest.first() {
        let run = rest.iter().take(MOST).take_while(|&&number| number == first).count();
        let taken = match u8::try_from(run) {
            Ok(count @ 2..) => {
                out.extend([count, run_byte(first, depth)]);
                run
            }
            _ => {
                let pair = rest.windows(2).position(|two| matches!(two, [a, b] if a == b));
                let length = pair.unwrap_or(rest.len()).min(MOST);
                literal(rest.get(..length).unwrap_or_default(), depth, out);
                length
            }
        };
        rest = rest.get(taken..).unwrap_or_default();
    }
}

/// The byte of a run: the number, or for 4 bits the number twice, since a run takes the two halves in turn.
fn run_byte(number: u8, depth: u8) -> u8 {
    if depth == 4 { (number << 4) | number } else { number }
}

/// Pixels as they are: 0, their number, then the pixels, padded to a whole 16-bit word. A 0 before a 1 or a 2 means something
/// else, so one or two pixels are runs of one each.
fn literal(pixels: &[u8], depth: u8, out: &mut Vec<u8>) {
    let Some(count) = u8::try_from(pixels.len()).ok().filter(|&count| count >= 3) else {
        out.extend(pixels.iter().flat_map(|&number| [1, run_byte(number, depth)]));
        return;
    };
    out.extend([0, count]);
    let start = out.len();
    pack(pixels, depth, out);
    out.resize(start + (out.len() - start).next_multiple_of(2), 0);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/bmp/run_length/tests.rs"]
mod tests;
