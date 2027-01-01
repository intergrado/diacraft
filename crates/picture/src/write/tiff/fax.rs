//! The three fax compressions of bi-level rows, over the code tables and the Group 4 encoder of the `fax` crate, written
//! straight into the file.
//!
//! A row here is packed, the first pixel in the highest bit of its first byte, and a set bit is black.

use std::fmt;
use std::io::{self, Write};

use ::fax::encoder::Encoder;
use ::fax::maps::{EOL, black, white};
use ::fax::{BitWriter, Bits, Color};

use super::strips::unwritten;
use crate::PictureError;

/// Codes as whole bytes in `out`, the highest bit of a byte first.
struct Codes<'a, W> {
    out: &'a mut W,
    /// The bits that wait for a whole byte, in the low `count` bits.
    pending: u32,
    count: u8,
}

impl<'a, W: Write> Codes<'a, W> {
    fn new(out: &'a mut W) -> Self {
        Self { out, pending: 0, count: 0 }
    }

    /// Zeros to the end of the byte.
    fn pad(&mut self) -> io::Result<()> {
        match self.count {
            0 => Ok(()),
            count => self.write(Bits { data: 0, len: 8 - count }),
        }
    }
}

impl<W: Write> BitWriter for Codes<'_, W> {
    type Error = io::Error;

    fn write(&mut self, bits: Bits) -> io::Result<()> {
        // At most 7 bits wait, and a code has at most 16.
        self.pending = (self.pending << bits.len) | u32::from(bits.data);
        self.count += bits.len;
        while self.count >= 8 {
            self.count -= 8;
            let [.., byte] = (self.pending >> self.count).to_be_bytes();
            self.out.write_all(&[byte])?;
        }
        Ok(())
    }
}

/// A strip in Modified Huffman: each row starts on a byte and has no end mark.
pub(super) fn modified_huffman<W: Write>(rows: impl Iterator<Item = impl AsRef<[u8]>>, width: u32, out: &mut W) -> Result<(), PictureError> {
    let width = row_width(width)?;
    let mut codes = Codes::new(out);
    for row in rows {
        runs(&mut codes, row.as_ref(), width)?;
        codes.pad().map_err(unwritten)?;
    }
    Ok(())
}

/// A strip in Group 3 of one dimension: each row begins with the end-of-line code.
pub(super) fn group_3<W: Write>(rows: impl Iterator<Item = impl AsRef<[u8]>>, width: u32, out: &mut W) -> Result<(), PictureError> {
    let width = row_width(width)?;
    let mut codes = Codes::new(out);
    for row in rows {
        put(&mut codes, EOL)?;
        runs(&mut codes, row.as_ref(), width)?;
    }
    codes.pad().map_err(unwritten)
}

/// The rows of a whole picture in Group 4, with its end-of-block mark.
pub(super) fn group_4<W: Write>(rows: impl Iterator<Item = impl AsRef<[u8]>>, width: u32, out: &mut W) -> Result<(), PictureError> {
    let width = row_width(width)?;
    let mut encoder = Encoder::new(Codes::new(out));
    for row in rows {
        // The encoder asserts on its input: it gets exactly `width` pixels.
        encoder.encode_line((0..width).map(|x| pixel(row.as_ref(), x)), width).map_err(unwritten)?;
    }
    encoder.finish().and_then(|mut codes| codes.pad()).map_err(unwritten)
}

/// A width the `fax` crate takes: its Group 4 encoder counts along a row in 16 bits with a sign.
fn row_width(width: u32) -> Result<u16, PictureError> {
    let fits = u16::try_from(width).ok().filter(|&width| width <= i16::MAX.unsigned_abs());
    fits.ok_or_else(|| PictureError::Refused(format!("a row of a fax-compressed TIFF is at most 32,767 pixels, not {width}")))
}

/// The codes of one row: its runs of white and black in turn, white first, even a white run of none.
fn runs<W: BitWriter<Error: fmt::Display>>(writer: &mut W, row: &[u8], width: u16) -> Result<(), PictureError> {
    let mut color = Color::White;
    let mut start = 0;
    for x in 0..width {
        if pixel(row, x) != color {
            run(writer, color, x - start)?;
            color = !color;
            start = x;
        }
    }
    run(writer, color, width - start)
}

/// The codes of one run: a make-up code for each 2,560, one for the other 64s, then one code below 64.
fn run<W: BitWriter<Error: fmt::Display>>(writer: &mut W, color: Color, mut length: u16) -> Result<(), PictureError> {
    while length >= 2_560 {
        code(writer, color, 2_560)?;
        length -= 2_560;
    }
    if length >= 64 {
        code(writer, color, length - length % 64)?;
    }
    code(writer, color, length % 64)
}

/// The one code of `length`, which only a length below 64 or a multiple of 64 up to 2,560 has.
fn code<W: BitWriter<Error: fmt::Display>>(writer: &mut W, color: Color, length: u16) -> Result<(), PictureError> {
    let bits = match color {
        Color::White => white::encode(length),
        Color::Black => black::encode(length),
    };
    put(writer, bits.ok_or_else(|| PictureError::Refused(format!("no fax code for a run of {length} pixels")))?)
}

fn put<W: BitWriter<Error: fmt::Display>>(writer: &mut W, bits: Bits) -> Result<(), PictureError> {
    writer.write(bits).map_err(unwritten)
}

/// The colour of pixel `x` of `row`.
fn pixel(row: &[u8], x: u16) -> Color {
    let set = row.get(usize::from(x / 8)).is_some_and(|byte| byte & (0x80_u8 >> (x % 8)) != 0);
    if set { Color::Black } else { Color::White }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/tiff/fax/tests.rs"]
mod tests;
