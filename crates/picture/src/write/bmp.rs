//! The writer of BMP files: the two headers, the colour table or the masks, and the rows from the bottom up, plain or as run
//! lengths.

mod run_length;

use std::io::{self, Write};

use super::png::{pack, pixels_per_metre};
use crate::{BmpChoices, Choices, ColorFormat, PictureError, Pixels, reduce_opaque};

/// The bytes of the file header and the info header, 14 and 40.
const HEADERS: usize = 54;
/// The info header begins with its own size.
const INFO_HEADER: u32 = 40;

/// The compressions the info header names.
const UNCOMPRESSED: u32 = 0;
const RLE8: u32 = 1;
const RLE4: u32 = 2;
const BIT_FIELDS: u32 = 3;

/// The bits of red, green and blue in a 16-bit pixel.
const MASKS: [u32; 3] = [0xF800, 0x07E0, 0x001F];

/// Where the headers hold the size of the file and the size of the pixels.
const FILE_SIZE_AT: usize = 2;
const DATA_SIZE_AT: usize = 34;

/// The pixels of a file, and what its headers say of them.
struct Bitmap<'a> {
    bits: u16,
    compression: u32,
    /// The colours of the table, 0 without one.
    colours: u32,
    /// What stands between the headers and the pixels: the colour table, the masks or nothing.
    table: Vec<u8>,
    rows: Rows<'a>,
}

/// What the rows are made from: the picture itself, or a palette number to each pixel, the one working copy of it.
enum Rows<'a> {
    /// Blue, green and red, a byte each.
    Bgr(&'a Pixels),
    /// 5 bits of red, 6 of green and 5 of blue.
    High(&'a Pixels),
    /// Palette numbers of 1, 4 or 8 bits, packed.
    Packed(Vec<u8>, u8),
    /// Palette numbers of 4 or 8 bits, as run lengths.
    RunLengths(Vec<u8>, u8),
}

/// The lengths that the headers hold.
struct Lengths {
    file: u32,
    pixels_at: u32,
    data: u32,
}

/// The bytes of a BMP file of `pixels`, as `choices` asks.
///
/// Rows run from the bottom up. A BMP has no see-through pixel here: each pixel shows the colour it holds.
///
/// # Errors
///
/// A choice that BMP does not offer, or a file of 4 GiB or more.
pub fn bmp(pixels: &Pixels, choices: &BmpChoices) -> Result<Vec<u8>, PictureError> {
    Choices::Bmp(*choices).check()?;
    let bitmap = match choices.color {
        ColorFormat::True24 => true_color(pixels),
        ColorFormat::High16 => high_color(pixels),
        _ => indexed(pixels, choices)?,
    };
    file(pixels, &bitmap)
}

/// Blue, green and red, a byte each.
fn true_color(pixels: &Pixels) -> Bitmap<'_> {
    Bitmap { bits: 24, compression: UNCOMPRESSED, colours: 0, table: Vec::new(), rows: Rows::Bgr(pixels) }
}

/// 5 bits of red, 6 of green and 5 of blue, behind their masks.
fn high_color(pixels: &Pixels) -> Bitmap<'_> {
    let table = MASKS.into_iter().flat_map(u32::to_le_bytes).collect();
    Bitmap { bits: 16, compression: BIT_FIELDS, colours: 0, table, rows: Rows::High(pixels) }
}

/// A channel of 8 bits as the nearest of the levels 0 to `most`.
fn level(channel: u8, most: u16) -> u16 {
    (u16::from(channel) * most + 127) / 255
}

/// Palette numbers of 1, 4 or 8 bits, packed or as run lengths, behind a table of the colours in use.
fn indexed(pixels: &Pixels, choices: &BmpChoices) -> Result<Bitmap<'static>, PictureError> {
    let picture = reduce_opaque(pixels, choices.color, choices.reduction);
    let depth = choices.color.bits();
    let colours = field(picture.palette.len())?;
    let table = picture.palette.iter().flat_map(|&[r, g, b]| [b, g, r, 0]).collect();
    let (compression, rows) = if choices.run_lengths {
        (if depth == 4 { RLE4 } else { RLE8 }, Rows::RunLengths(picture.indices, depth))
    } else {
        (UNCOMPRESSED, Rows::Packed(picture.indices, depth))
    };
    Ok(Bitmap { bits: u16::from(depth), compression, colours, table, rows })
}

/// Writes the rows from the bottom up, one at a time.
fn pixel_rows(width: u32, rows: &Rows<'_>, out: &mut impl Write) -> io::Result<()> {
    let width = (width as usize).max(1);
    match rows {
        Rows::Bgr(pixels) => padded(quads(pixels).chunks_exact(width).rev(), out, |row, line| {
            line.extend(row.iter().flat_map(|&[r, g, b, _]| [b, g, r]));
        }),
        Rows::High(pixels) => padded(quads(pixels).chunks_exact(width).rev(), out, |row, line| {
            let value = |[r, g, b, _]: [u8; 4]| (level(r, 31) << 11) | (level(g, 63) << 5) | level(b, 31);
            line.extend(row.iter().flat_map(|&pixel| value(pixel).to_le_bytes()));
        }),
        Rows::Packed(numbers, depth) => padded(numbers.chunks_exact(width).rev(), out, |row, line| pack(row, *depth, line)),
        Rows::RunLengths(numbers, depth) => run_length::encode(numbers, width, *depth, out),
    }
}

/// Writes each row as `push` makes it, padded to 4 bytes, holding one row.
fn padded<'a, T: 'a>(rows: impl Iterator<Item = &'a [T]>, out: &mut impl Write, push: impl Fn(&[T], &mut Vec<u8>)) -> io::Result<()> {
    let mut line = Vec::new();
    for row in rows {
        line.clear();
        push(row, &mut line);
        line.resize(line.len().next_multiple_of(4), 0);
        out.write_all(&line)?;
    }
    Ok(())
}

/// The pixels as red, green, blue and alpha.
fn quads(pixels: &Pixels) -> &[[u8; 4]] {
    pixels.rgba().as_chunks::<4>().0
}

/// The file header, the info header, the table and the rows, the two sizes filled in once the rows are written.
fn file(pixels: &Pixels, bitmap: &Bitmap<'_>) -> Result<Vec<u8>, PictureError> {
    // Where the pixels start, before there are any.
    let pixels_at = lengths(bitmap.table.len(), 0)?.pixels_at;
    let (across, down) = pixels.ppi();
    let mut out = b"BM".to_vec();
    // The size of the file, two reserved fields of 0 and where the pixels start. Then the size of the info header and the sides:
    // a positive height, so the rows run from the bottom up.
    let start = [0, 0, pixels_at, INFO_HEADER, pixels.width(), pixels.height()];
    out.extend(start.into_iter().flat_map(u32::to_le_bytes));
    // One plane, and the bits of a pixel.
    out.extend([1, bitmap.bits].into_iter().flat_map(u16::to_le_bytes));
    // The last field, the important colours, is 0: none is more important than another.
    let rest = [bitmap.compression, 0, pixels_per_metre(across), pixels_per_metre(down), bitmap.colours, 0];
    out.extend(rest.into_iter().flat_map(u32::to_le_bytes));
    out.extend_from_slice(&bitmap.table);
    // The length of rows that are not run lengths is known: the file takes its place once.
    if !matches!(bitmap.rows, Rows::RunLengths(..)) {
        out.reserve_exact(stride(pixels.width(), bitmap.bits).saturating_mul(pixels.height() as usize));
    }
    pixel_rows(pixels.width(), &bitmap.rows, &mut out).map_err(|error| PictureError::Refused(format!("the BMP cannot be written: {error}")))?;
    let lengths = lengths(bitmap.table.len(), out.len().saturating_sub(pixels_at as usize))?;
    for (at, value) in [(FILE_SIZE_AT, lengths.file), (DATA_SIZE_AT, lengths.data)] {
        if let Some(place) = out.get_mut(at..at + 4) {
            place.copy_from_slice(&value.to_le_bytes());
        }
    }
    Ok(out)
}

/// The bytes of a row of `width` pixels of `bits` bits, filled up to a multiple of 4.
fn stride(width: u32, bits: u16) -> usize {
    (width as usize).saturating_mul(usize::from(bits)).div_ceil(32).saturating_mul(4)
}

/// The lengths of a file with `table` bytes between its headers and its `data` bytes of pixels.
fn lengths(table: usize, data: usize) -> Result<Lengths, PictureError> {
    let pixels_at = HEADERS.checked_add(table).ok_or_else(too_large)?;
    let file = pixels_at.checked_add(data).ok_or_else(too_large)?;
    Ok(Lengths { file: field(file)?, pixels_at: field(pixels_at)?, data: field(data)? })
}

/// `length` as a 32-bit field of the headers.
fn field(length: usize) -> Result<u32, PictureError> {
    u32::try_from(length).map_err(|_| too_large())
}

fn too_large() -> PictureError {
    PictureError::Refused("a BMP file holds less than 4 GiB: lower the resolution or the size".to_owned())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/picture/src/write/bmp/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/picture/src/write/bmp/kani_proofs.rs"]
mod kani_proofs;
