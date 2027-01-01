//! Pages of JPEG pieces (compression 7): each strip or tile is a JPEG, with the quantization and code tables of the page (tag 347) put in front.
//!
//! Each piece is read by the `zune-jpeg` crate, which the page's JPEG pictures are read by, and not through the `tiff` crate, which makes a
//! buffer of the size a piece says it is before it looks at the piece's size. Here the size in the header of a piece is held against its size first,
//! and the decoder is held to it too. What all pieces are decoded to is held against the page, and the scans of one piece are counted.

use ::tiff::tags::Tag;
use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;

use super::pieces::{Piece, Pieces};
use super::{Reader, bits_of, number, unread};
use crate::painting::picture::{check_size, header_size};

/// The most bytes of tables that all pieces of a page share: each piece reads them.
const MAX_TABLES: usize = 64 * 1024;
/// The pixels that the pieces of a page may be decoded to past four times its own: a tile at an edge of a page is decoded whole.
const SPARE_PIXELS: u64 = 4 * 1024 * 1024;
/// The most scans of one piece. A progressive JPEG has about ten, and each one is work on every pixel.
const MAX_SCANS: usize = 32;
/// A JFIF header: the three components of a JPEG that has one are YCbCr, whatever else it says.
const JFIF: [u8; 18] = [0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F', 0, 1, 1, 0, 0, 1, 0, 1, 0, 0];

/// What the three components, or the one, of a page are.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Colors {
    Gray,
    /// Red, green and blue, not turned.
    Rgb,
    /// YCbCr, turned to red, green and blue.
    Ycbcr,
}

/// The samples of the page of `width` by `height` pixels: one a pixel of a gray page, three of the others.
pub(super) fn samples(decoder: &mut Reader<'_>, bytes: &[u8], colors: Colors, width: u32, height: u32) -> Result<Vec<u8>, String> {
    let channels = if colors == Colors::Gray { 1 } else { 3 };
    let eight = bits_of(decoder)?.iter().all(|&bits| bits == 8);
    if !eight || usize::from(number(decoder, Tag::SamplesPerPixel)?.unwrap_or(1)) != channels {
        return Err("a TIFF with JPEG compression of a form that DiaCraft does not draw".to_owned());
    }
    let tables = tables(decoder)?;
    let mut pieces = Pieces::of(decoder, bytes, (width, height))?;
    let across = width as usize * channels;
    let mut page = vec![0; across * height as usize];
    let mut left = u64::from(width) * u64::from(height) * 4 + SPARE_PIXELS;
    for index in 0..pieces.count() {
        let piece = pieces.piece(index, tables.len() as u64)?;
        let stream = stream(&tables, piece.data, colors)?;
        let size = frame(&stream, &piece)?;
        // A JPEG is decoded in whole blocks of up to 16 pixels.
        let blocks = u64::from(size.0.next_multiple_of(16)) * u64::from(size.1.next_multiple_of(16));
        left = left.checked_sub(blocks).ok_or_else(|| "a TIFF with JPEG compression whose pieces are much larger than its page".to_owned())?;
        let (decoded, line) = decode(&stream, size, colors, channels)?;
        let shown = piece.shown.0 as usize * channels;
        for row in 0..piece.shown.1 as usize {
            let from = decoded.get(row * line..row * line + shown);
            let start = (piece.at.1 as usize + row) * across + piece.at.0 as usize * channels;
            if let (Some(from), Some(to)) = (from, page.get_mut(start..start + shown)) {
                to.copy_from_slice(from);
            }
        }
    }
    // A gray page may have 0 for white.
    if colors == Colors::Gray && number(decoder, Tag::PhotometricInterpretation)? == Some(0) {
        page.iter_mut().for_each(|v| *v = u8::MAX - *v);
    }
    Ok(page)
}

/// The tables of the page without their start and end marks, or none.
fn tables(decoder: &mut Reader<'_>) -> Result<Vec<u8>, String> {
    let Some(value) = decoder.find_tag(Tag::JPEGTables).map_err(unread)? else { return Ok(Vec::new()) };
    let tables = value.into_u8_vec().map_err(unread)?;
    let inner = tables.strip_prefix(&[0xFF, 0xD8]).and_then(|rest| rest.strip_suffix(&[0xFF, 0xD9]));
    match inner {
        Some(inner) if inner.len() <= MAX_TABLES => Ok(inner.to_vec()),
        _ => Err("a TIFF with JPEG compression whose tables are no JPEG".to_owned()),
    }
}

/// The JPEG of one piece: its start mark, a JFIF header for a page of YCbCr, the tables and the rest of the piece.
fn stream(tables: &[u8], data: &[u8], colors: Colors) -> Result<Vec<u8>, String> {
    let rest = data.strip_prefix(&[0xFF, 0xD8]).ok_or_else(|| "a TIFF with JPEG compression whose piece is no JPEG".to_owned())?;
    let jfif: &[u8] = if colors == Colors::Ycbcr { &JFIF } else { &[] };
    Ok([&[0xFF, 0xD8][..], jfif, tables, rest].concat())
}

/// The size that the frame header of one piece says, held against the piece and the picture limits.
fn frame(stream: &[u8], piece: &Piece<'_>) -> Result<(u32, u32), String> {
    let (width, height) = header_size(stream).ok_or_else(unreadable)?;
    let (whole, shown) = (piece.whole, piece.shown);
    if width < shown.0 || height < shown.1 || width > whole.0 || height > whole.1 {
        return Err(format!(
            "a TIFF with JPEG compression that holds a picture of {width} by {height} pixels in a piece of {} by {}",
            whole.0, whole.1
        ));
    }
    check_size(width, height)?;
    Ok((width, height))
}

fn unreadable() -> String {
    "a TIFF with JPEG compression that does not read".to_owned()
}

/// The samples of one piece, of the `size` that its frame header says, and the bytes of a row of them.
fn decode(stream: &[u8], size: (u32, u32), colors: Colors, channels: usize) -> Result<(Vec<u8>, usize), String> {
    let (width, height) = size;
    let options = DecoderOptions::default().set_max_width(width as usize).set_max_height(height as usize).jpeg_set_max_scans(MAX_SCANS);
    let mut jpeg = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(stream), options);
    jpeg.decode_headers().map_err(|e| format!("a TIFF with JPEG compression that does not read: {e:?}"))?;
    let output = match (colors, jpeg.input_colorspace()) {
        (Colors::Gray, Some(ColorSpace::Luma)) => ColorSpace::Luma,
        // Asked for what they are, the components come out as they are.
        (Colors::Rgb, Some(found @ (ColorSpace::RGB | ColorSpace::YCbCr))) => found,
        (Colors::Ycbcr, Some(ColorSpace::YCbCr)) => ColorSpace::RGB,
        _ => return Err("a TIFF with JPEG compression whose components are not those it says".to_owned()),
    };
    jpeg.set_options(options.jpeg_set_out_colorspace(output));
    let decoded = jpeg.decode().map_err(|e| format!("a TIFF with JPEG compression that does not decode: {e:?}"))?;
    let line = width as usize * channels;
    if decoded.len() != line * height as usize {
        return Err("a TIFF with JPEG compression whose size does not fit its header".to_owned());
    }
    Ok((decoded, line))
}
