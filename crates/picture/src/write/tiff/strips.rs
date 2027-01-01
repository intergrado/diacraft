//! The strips of a TIFF, each compressed on its own, straight into the file.

use std::io::{self, Write};
use std::ops::Range;

use ::weezl::{BitOrder, encode::Encoder};

use super::fax::{group_3, group_4, modified_huffman};
use super::packbits::pack;
use super::samples::Samples;
use crate::{PictureError, TiffCompression};

/// The bytes an uncompressed strip aims at, as TIFF 6.0 recommends.
const STRIP_BYTES: usize = 8 * 1024;

/// The buffer LZW's bytes wait in on their way to the file. The `weezl` crate's own is 16 MiB.
const LZW_BUFFER: usize = 4 * 1024;

/// The rows of each strip but the last, which holds the rest. Group 4 holds the whole picture in one.
pub(super) fn strip_rows(samples: &Samples<'_>, compression: TiffCompression) -> u32 {
    let height = samples.size.1;
    match compression {
        TiffCompression::Group4 => height,
        _ => rows_per_strip(samples.row_bytes, height),
    }
}

/// The rows of a strip: as many as [`STRIP_BYTES`] holds, one at least.
fn rows_per_strip(row_bytes: usize, height: u32) -> u32 {
    let rows = STRIP_BYTES / row_bytes.max(1);
    u32::try_from(rows).unwrap_or(height).min(height).max(1)
}

/// Writes the strip of the rows `rows` of `samples` in `compression` to `out`, holding a row at a time.
pub(super) fn strip(samples: &Samples<'_>, compression: TiffCompression, rows: Range<u32>, out: &mut impl Write) -> Result<(), PictureError> {
    let width = samples.size.0;
    let mut rows = samples.rows(rows);
    match compression {
        TiffCompression::None => rows.try_for_each(|row| out.write_all(&row)).map_err(unwritten),
        TiffCompression::ModifiedHuffman => modified_huffman(rows, width, out),
        TiffCompression::Group3 => group_3(rows, width, out),
        TiffCompression::Group4 => group_4(rows, width, out),
        TiffCompression::Lzw => lzw(rows, out).map_err(unwritten),
        TiffCompression::Packbits => packbits(rows, out).map_err(unwritten),
    }
}

/// Why the file cannot be written.
pub(super) fn unwritten(error: impl std::fmt::Display) -> PictureError {
    PictureError::Refused(format!("the TIFF cannot be written: {error}"))
}

/// LZW as TIFF has it: highest bit first, and a code widens one entry early.
fn lzw(rows: impl Iterator<Item = Vec<u8>>, out: &mut impl Write) -> io::Result<()> {
    let mut encoder = Encoder::with_tiff_size_switch(BitOrder::Msb, 8);
    let mut stream = encoder.into_stream(out);
    stream.set_buffer_size(LZW_BUFFER);
    for row in rows {
        stream.encode(row.as_slice()).status?;
    }
    stream.encode_all(io::empty()).status
}

/// PackBits, each row on its own.
fn packbits(rows: impl Iterator<Item = Vec<u8>>, out: &mut impl Write) -> io::Result<()> {
    let mut packed = Vec::new();
    for row in rows {
        packed.clear();
        pack(&row, &mut packed);
        out.write_all(&packed)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/tiff/strips/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/picture/src/write/tiff/strips/kani_proofs.rs"]
mod kani_proofs;
