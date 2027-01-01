//! A TIFF's first page as straight RGBA: the one reader of the page, a paste, Convert to Group and the
//! header's size. It draws gray of 1, 2, 4, 8 and 16 bits, with or without alpha at 8 and 16, and RGB with or without alpha at 8 and 16,
//! uncompressed or compressed with LZW, PackBits or Deflate; and black and white in the fax compressions Modified Huffman, Group 3 in one
//! dimension and Group 4, with either photometric interpretation and either bit order; colors from a palette of 1, 2, 4 and 8 bits; and gray, RGB and YCbCr
//! in JPEG pieces (compression 7), strips or tiles. Any other form is refused in words that name it.

mod fax;
mod jpeg;
mod palette;
mod pieces;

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

/// One gray sample of 8 bits a pixel.
const GRAY: Layout = Layout { samples: 1, bits: 8, alpha: false, premultiplied: false };
/// Three samples of 8 bits a pixel: red, green and blue.
const RGB: Layout = Layout { samples: 3, bits: 8, alpha: false, premultiplied: false };

/// The bytes of the file as the decoder reads them, no more than `left` of them in all. A compressed piece of a page may say it is short and
/// make the decoder read far past it, and many pieces may lie over the same bytes, so the lengths a file gives bound nothing.
struct Metered<'a> {
    bytes: Cursor<&'a [u8]>,
    left: u64,
    patch: Option<Patch>,
}

/// Bytes read in place of the file's: the first `length` of `bytes`, at `place`.
#[derive(Clone, Copy)]
struct Patch {
    place: u64,
    bytes: [u8; 4],
    length: usize,
}

/// How the samples of a pixel lie: how many, how many bits each has, and whether the last is alpha, given straight or premultiplied.
struct Layout {
    samples: usize,
    bits: u8,
    alpha: bool,
    premultiplied: bool,
}

/// What the pieces of a page of a form that is drawn hold.
enum Form {
    /// Samples that the `tiff` crate decodes.
    Samples,
    Fax(fax::Way),
    Jpeg(jpeg::Colors),
    Palette,
}

type Reader<'a> = Decoder<Metered<'a>>;

impl Read for Metered<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let most = into.len().min(STEP);
        let Some(part) = into.get_mut(..most) else { return Ok(0) };
        let at = self.bytes.position();
        let read = self.bytes.read(part)?;
        if let Some(patch) = self.patch {
            for (index, &byte) in patch.bytes.iter().enumerate().take(patch.length) {
                let offset = patch.place.saturating_add(index as u64).checked_sub(at).and_then(|by| usize::try_from(by).ok()).filter(|&by| by < read);
                if let Some(into) = offset.and_then(|by| part.get_mut(by)) {
                    *into = byte;
                }
            }
        }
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
    let mut decoder = open(bytes, None)?;
    let (width, height) = decoder.dimensions().map_err(unread)?;
    check_size(width, height)?;
    agree(width, height, expect)?;
    let form = check_form(&mut decoder)?;
    check_pieces(&mut decoder, width, height)?;
    let pixels = width as usize * height as usize;
    let rgba = match form {
        Form::Samples => samples(&mut decoder, width, height)?,
        Form::Fax(way) => straight(&fax::gray(&mut decoder, bytes, way, width, height)?, &GRAY, pixels)?,
        Form::Jpeg(colors) => {
            let layout = if colors == jpeg::Colors::Gray { &GRAY } else { &RGB };
            straight(&jpeg::samples(&mut decoder, bytes, colors, width, height)?, layout, pixels)?
        }
        Form::Palette => palette::rgba(&mut decoder, bytes, width, height)?,
    };
    Ok(Raw { width, height, rgba })
}

/// The decoder of the file `bytes`, which reads no more of it than the file holds twice over, and `patch` in place of the file's bytes.
fn open(bytes: &[u8], patch: Option<Patch>) -> Result<Reader<'_>, String> {
    let file = Metered { bytes: Cursor::new(bytes), left: (bytes.len() as u64).saturating_mul(2).saturating_add(SPARE), patch };
    Ok(Decoder::new(file).map_err(unread)?.with_limits(limits()))
}

/// The straight RGBA of a page of samples that the `tiff` crate decodes.
fn samples(decoder: &mut Reader<'_>, width: u32, height: u32) -> Result<Vec<u8>, String> {
    let layout = layout_of(decoder)?;
    let samples = decoded(decoder)?;
    let (columns, rows) = (width as usize, height as usize);
    let samples = if layout.bits < 8 {
        // 255, 85 and 17: each value of the depth, spread over 8 bits.
        unpack(&samples, columns, rows, layout.bits, u8::MAX / ((1u8 << layout.bits) - 1))
    } else {
        samples
    };
    straight(&samples, &layout, columns * rows)
}

/// The decoded samples of the page, a 16-bit one as its high byte.
fn decoded(decoder: &mut Reader<'_>) -> Result<Vec<u8>, String> {
    match decoder.read_image().map_err(|e| format!("a TIFF that does not decode: {e}"))? {
        DecodingResult::U8(samples) => Ok(samples),
        DecodingResult::U16(samples) => Ok(samples.iter().map(|s| s.to_be_bytes()[0]).collect()),
        _ => Err("a TIFF of numbers that are not whole and unsigned".to_owned()),
    }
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

/// What the page holds, or, in words that name the form, that it is a compression, colors or a layout this reader does not draw.
fn check_form(decoder: &mut Reader<'_>) -> Result<Form, String> {
    let refused = |what: &str| Err(format!("a TIFF {what}"));
    let compression = number(decoder, Tag::Compression)?.unwrap_or(1);
    match compression {
        1..=5 | 7 | 8 | 32_773 | 32_946 => {}
        6 => return refused("with JPEG compression"),
        _ => return refused("with a compression that DiaCraft does not read"),
    }
    let photometric = number(decoder, Tag::PhotometricInterpretation)?;
    match photometric {
        Some(0..=3 | 5 | 6) => {}
        Some(8..=10) => return refused("of CIE Lab colours"),
        _ => return refused("of colours that DiaCraft does not read"),
    }
    let separate = number(decoder, Tag::PlanarConfiguration)? == Some(2);
    if separate && number(decoder, Tag::SamplesPerPixel)?.unwrap_or(1) > 1 {
        return refused("of colours in separate planes");
    }
    match (compression, photometric) {
        (2..=4, _) => fax_form(decoder, compression, photometric),
        (7, Some(0 | 1)) => Ok(Form::Jpeg(jpeg::Colors::Gray)),
        (7, Some(2)) => Ok(Form::Jpeg(jpeg::Colors::Rgb)),
        (7, Some(6)) => Ok(Form::Jpeg(jpeg::Colors::Ycbcr)),
        (7, Some(5)) => refused("of CMYK colors with JPEG compression"),
        (7, _) => refused("with JPEG compression of a form that DiaCraft does not draw"),
        (_, Some(3)) => Ok(Form::Palette),
        (_, Some(5)) => refused("of CMYK colours"),
        (_, Some(6)) => refused("of YCbCr colours"),
        _ => Ok(Form::Samples),
    }
}

/// The fax compression of a page of one bit, white and black.
fn fax_form(decoder: &mut Reader<'_>, compression: u16, photometric: Option<u16>) -> Result<Form, String> {
    let one_bit = bits_of(decoder)? == [1] && number(decoder, Tag::SamplesPerPixel)?.unwrap_or(1) == 1;
    if !one_bit || !matches!(photometric, Some(0 | 1)) {
        return Err("a TIFF with fax compression that is not black and white".to_owned());
    }
    Ok(Form::Fax(match compression {
        2 => fax::Way::Huffman,
        3 => fax::Way::Group3,
        _ => fax::Way::Group4,
    }))
}

/// The bits of each sample, 1 when the file does not say.
fn bits_of(decoder: &mut Reader<'_>) -> Result<Vec<u16>, String> {
    let bits = decoder.find_tag_unsigned_vec::<u16>(Tag::BitsPerSample).map_err(unread)?;
    Ok(bits.unwrap_or_else(|| vec![1]))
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

/// The 1, 2 or 4 bits of each pixel of a page, whose rows are padded to a byte, each as a byte and times `scale`.
fn unpack(packed: &[u8], width: usize, height: usize, bits: u8, scale: u8) -> Vec<u8> {
    let bits = usize::from(bits);
    let row = (width * bits).div_ceil(8);
    let top = (1u16 << bits) - 1;
    let mut out = Vec::with_capacity(width * height);
    for line in packed.chunks_exact(row).take(height) {
        for bit in (0..width).map(|x| x * bits) {
            let byte = line.get(bit / 8).copied().unwrap_or(0);
            let value = (u16::from(byte) >> (8 - bits - bit % 8)) & top;
            out.push(u8::try_from(value * u16::from(scale)).unwrap_or(u8::MAX));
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
