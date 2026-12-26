//! A TIFF's first page as straight RGBA: the one reader of the page, a paste, Convert to Group and the
//! header's size. It draws grey of 1, 2, 4, 8 and 16 bits, with or without alpha at 8 and 16, and RGB with or without alpha at 8 and 16,
//! uncompressed or compressed with LZW, PackBits or Deflate. Any other form is refused in words that name it.

use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::panic::{AssertUnwindSafe, catch_unwind};

use ::tiff::ColorType;
use ::tiff::TiffError;
use ::tiff::decoder::{ChunkType, Decoder, DecodingResult, Limits};
use ::tiff::tags::Tag;

use super::{Raw, agree, check_size};
use crate::frames::limits::MAX_PICTURE_PIXELS;

/// The most samples a pixel may have, drawn or passed over.
const MAX_SAMPLES: u16 = 8;
/// The longest side of a tile: the decoder holds a whole row of one.
const MAX_TILE_SIDE: u32 = 16_384;
/// The most bytes given to the decoder at one time, which is the most it can read ahead past the end of a piece.
const STEP: usize = 512;
/// What may be read beyond twice the file's length: the reading ahead of some 65,000 pieces.
const SPARE: u64 = 32 * 1024 * 1024;

/// The bytes of the file as the decoder reads them, no more than `left` of them in all. A compressed piece of a page may say it is short and
/// make the decoder read far past it, and many pieces may lie over the same bytes, so the lengths a file gives bound nothing.
struct Metered<'a> {
    bytes: Cursor<&'a [u8]>,
    left: u64,
}

/// How the samples of a pixel lie: how many, how many bits each has, and whether the last is alpha, given straight or premultiplied.
struct Layout {
    samples: usize,
    bits: u8,
    alpha: bool,
    premultiplied: bool,
}

type Reader<'a> = Decoder<Metered<'a>>;

impl Read for Metered<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let most = into.len().min(STEP);
        let Some(part) = into.get_mut(..most) else { return Ok(0) };
        let read = self.bytes.read(part)?;
        self.left = self.left.checked_sub(read as u64).ok_or_else(|| io::Error::other("more is read of it than the file holds"))?;
        Ok(read)
    }
}

impl Seek for Metered<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.bytes.seek(to)
    }
}

/// The size of the first page, from the file's first directory, with no pixel read.
pub(super) fn header(bytes: &[u8]) -> Option<(u32, u32)> {
    catch_unwind(AssertUnwindSafe(|| Decoder::new(Cursor::new(bytes)).ok()?.dimensions().ok())).ok().flatten()
}

/// The pixels of the first page of the TIFF `bytes`, `expect` being the size a caller counted for it from the header ([`agree`]).
///
/// The size, the form and the pieces are checked before any pixel buffer is made, and the reading of the file is bounded as it goes. Alpha that is premultiplied ("associated")
/// comes out straight, and a 16-bit sample as its high byte.
///
/// # Errors
/// In words, for a file that does not read or decode within those limits, and for a form this reader does not draw.
pub(crate) fn decode_tiff(bytes: &[u8], expect: Option<(u32, u32)>) -> Result<Raw, String> {
    let file = Metered { bytes: Cursor::new(bytes), left: (bytes.len() as u64).saturating_mul(2).saturating_add(SPARE) };
    let mut decoder = Decoder::new(file).map_err(unread)?.with_limits(limits());
    let (width, height) = decoder.dimensions().map_err(unread)?;
    check_size(width, height)?;
    agree(width, height, expect)?;
    check_form(&mut decoder)?;
    check_pieces(&mut decoder, width, height)?;
    let layout = layout_of(&mut decoder)?;
    let samples: Vec<u8> = match decoder.read_image().map_err(|e| format!("a TIFF that does not decode: {e}"))? {
        DecodingResult::U8(samples) => samples,
        DecodingResult::U16(samples) => samples.iter().map(|s| s.to_be_bytes()[0]).collect(),
        _ => return Err("a TIFF of numbers that are not whole and unsigned".to_owned()),
    };
    let (columns, rows) = (width as usize, height as usize);
    let samples = if layout.bits < 8 { unpack(&samples, columns, rows, layout.bits) } else { samples };
    let rgba = straight(&samples, &layout, columns * rows)?;
    Ok(Raw { width, height, rgba })
}

/// What the decoder may allocate.
fn limits() -> Limits {
    let mut limits = Limits::default();
    // Four 16-bit samples a pixel at the most pixels.
    limits.decoding_buffer_size = usize::try_from(MAX_PICTURE_PIXELS.saturating_mul(8)).unwrap_or(usize::MAX);
    limits.intermediate_buffer_size = limits.decoding_buffer_size;
    limits.ifd_value_size = 1024 * 1024;
    limits
}

fn unread(error: TiffError) -> String {
    format!("a TIFF that does not read: {error}")
}

/// The value of a tag of one whole number.
fn number(decoder: &mut Reader<'_>, tag: Tag) -> Result<Option<u16>, String> {
    decoder.find_tag_unsigned::<u16>(tag).map_err(unread)
}

/// Refuses, in words that name the form, a compression, colours or a layout this reader does not draw.
fn check_form(decoder: &mut Reader<'_>) -> Result<(), String> {
    let refused = |what: &str| Err(format!("a TIFF {what}"));
    match number(decoder, Tag::Compression)?.unwrap_or(1) {
        1 | 5 | 8 | 32_773 | 32_946 => {}
        2..=4 => return refused("with fax compression"),
        6 | 7 => return refused("with JPEG compression"),
        _ => return refused("with a compression that DiaCraft does not read"),
    }
    match number(decoder, Tag::PhotometricInterpretation)? {
        Some(0..=2) => {}
        Some(3) => return refused("of colours from a palette"),
        Some(5) => return refused("of CMYK colours"),
        Some(6) => return refused("of YCbCr colours"),
        Some(8..=10) => return refused("of CIE Lab colours"),
        _ => return refused("of colours that DiaCraft does not read"),
    }
    let separate = number(decoder, Tag::PlanarConfiguration)? == Some(2);
    if separate && number(decoder, Tag::SamplesPerPixel)?.unwrap_or(1) > 1 {
        return refused("of colours in separate planes");
    }
    Ok(())
}

/// Refuses a layout whose pieces would take far more to decode than the page holds: more samples a pixel than are ever drawn, and tiles that are
/// very long or that pad the page far past its size.
fn check_pieces(decoder: &mut Reader<'_>, width: u32, height: u32) -> Result<(), String> {
    if number(decoder, Tag::SamplesPerPixel)?.unwrap_or(1) > MAX_SAMPLES {
        return Err("a TIFF of more samples a pixel than DiaCraft draws".to_owned());
    }
    if decoder.get_chunk_type() == ChunkType::Tile {
        let (across, down) = decoder.chunk_dimensions();
        let padded = |side: u32, tile: u32| u64::from(side).div_ceil(u64::from(tile.max(1))).saturating_mul(u64::from(tile));
        let pixels = padded(width, across).saturating_mul(padded(height, down));
        if across > MAX_TILE_SIDE || down > MAX_TILE_SIDE || pixels > MAX_PICTURE_PIXELS.saturating_mul(2) {
            return Err(format!("a TIFF in tiles of {across} by {down} pixels, too large for its page"));
        }
    }
    Ok(())
}

fn layout_of(decoder: &mut Reader<'_>) -> Result<Layout, String> {
    // Of the samples past the colours, the first says whether it is alpha: 1 is premultiplied, 2 straight.
    let extra = decoder.find_tag_unsigned_vec::<u16>(Tag::ExtraSamples).map_err(unread)?.and_then(|all| all.first().copied());
    let color = decoder.colortype().map_err(unread)?;
    let (samples, bits, alpha) = match color {
        ColorType::Gray(bits @ (1 | 2 | 4 | 8 | 16)) => (1, bits, false),
        ColorType::GrayA(bits @ (8 | 16)) => (2, bits, true),
        ColorType::Multiband { bit_depth: bits @ (8 | 16), num_samples: 2 } => (2, bits, matches!(extra, Some(1 | 2))),
        ColorType::RGB(bits @ (8 | 16)) => (3, bits, false),
        ColorType::RGBA(bits @ (8 | 16)) => (4, bits, true),
        other => return Err(format!("a TIFF of a form that DiaCraft does not draw ({other:?})")),
    };
    Ok(Layout { samples, bits, alpha, premultiplied: alpha && extra == Some(1) })
}

/// The 1, 2 or 4 bits of each pixel of a grey page, whose rows are padded to a byte, as values of 8 bits.
fn unpack(packed: &[u8], width: usize, height: usize, bits: u8) -> Vec<u8> {
    let bits = usize::from(bits);
    let row = (width * bits).div_ceil(8);
    let top = (1u16 << bits) - 1;
    // 255, 85 and 17: each value of the depth, spread over 8 bits.
    let scale = 255 / top;
    let mut out = Vec::with_capacity(width * height);
    for line in packed.chunks_exact(row).take(height) {
        for bit in (0..width).map(|x| x * bits) {
            let byte = line.get(bit / 8).copied().unwrap_or(0);
            let value = (u16::from(byte) >> (8 - bits - bit % 8)) & top;
            out.push(u8::try_from(value * scale).unwrap_or(u8::MAX));
        }
    }
    out
}

/// Straight RGBA of `pixels` pixels laid as `layout` says.
fn straight(samples: &[u8], layout: &Layout, pixels: usize) -> Result<Vec<u8>, String> {
    let short = || "a TIFF that ends before its last pixel".to_owned();
    if pixels.checked_mul(layout.samples).is_none_or(|needed| samples.len() < needed) {
        return Err(short());
    }
    let mut rgba = Vec::with_capacity(pixels.saturating_mul(4));
    for pixel in samples.chunks_exact(layout.samples).take(pixels) {
        let [r, g, b, a] = match *pixel {
            [v] => [v, v, v, 255],
            [v, a] => [v, v, v, if layout.alpha { a } else { 255 }],
            [r, g, b] => [r, g, b, 255],
            [r, g, b, a] => [r, g, b, a],
            _ => return Err(short()),
        };
        if layout.premultiplied && a != 0 && a != 255 {
            let whole = |c: u8| u8::try_from((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).unwrap_or(u8::MAX);
            rgba.extend_from_slice(&[whole(r), whole(g), whole(b), a]);
        } else {
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    Ok(rgba)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/picture/tiff/tests.rs"]
mod tests;
