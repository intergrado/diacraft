//! The writer of PNG files: the rows one at a time into the compressor, and the chunks around them, plain or in the seven
//! passes of interlacing.

mod idat;
mod passes;

use std::borrow::Cow;
use std::io::{self, Write};

use flate2::Compression;
use flate2::write::ZlibEncoder;

use self::idat::Idat;
use self::passes::{Pass, passes};
use super::chunk;
use crate::{Choices, ColorFormat, Indexed, PictureError, Pixels, PngChoices, reduce};

/// The bytes every PNG file starts with.
const SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

/// The colour types the header names: three channels, a palette, four channels.
const RGB: u8 = 2;
const PALETTE: u8 = 3;
const RGBA: u8 = 6;

/// A picture as the file holds it.
struct Image<'a> {
    width: u32,
    height: u32,
    color_type: u8,
    /// The bits of a sample in the file.
    depth: u8,
    /// The bytes of a pixel in a row of the file, before it is packed.
    channels: usize,
    /// The bytes of a pixel in `samples`: 4 for the picture's own pixels, 1 for palette numbers.
    stored: usize,
    /// Rows from the top: the picture's own pixels, or a palette number to each pixel.
    samples: Cow<'a, [u8]>,
    /// The data of `PLTE`, empty without a palette.
    palette: Vec<u8>,
    /// The data of `tRNS`: the alpha of each entry up to the see-through one, empty without one.
    alphas: Vec<u8>,
}

/// The bytes of a PNG file of `pixels`, as `choices` asks.
///
/// 24-bit color takes three channels, or four when a pixel is not opaque. The other formats take a palette of 1, 4 or 8 bits. The
/// resolution goes into `pHYs`, and nothing that depends on the time or the program goes in.
///
/// # Errors
///
/// A choice that PNG does not offer, or data that a chunk cannot hold.
pub fn png(pixels: &Pixels, choices: &PngChoices) -> Result<Vec<u8>, PictureError> {
    Choices::Png(*choices).check()?;
    let image = match choices.color {
        ColorFormat::True24 => true_color(pixels),
        color => indexed(reduce(pixels, color, choices.reduction), color.bits()),
    };
    file(&image, pixels.ppi(), choices.interlace)
}

/// Pixels to the metre of a resolution in pixels to the inch.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a resolution is 1 to 65,535 pixels to the inch")]
pub(super) fn pixels_per_metre(ppi: f64) -> u32 {
    (ppi / 0.0254).round() as u32
}

/// Adds the palette numbers of `row` as `depth` bits each, the first in the high bits of a byte. The row ends on a whole byte.
pub(super) fn pack(row: &[u8], depth: u8, out: &mut Vec<u8>) {
    out.extend(row.chunks(usize::from(8 / depth).max(1)).map(|group| {
        let places = (0..8 / depth).rev();
        group.iter().zip(places).fold(0, |byte, (&number, place)| byte | (number << (place * depth)))
    }));
}

/// Red, green and blue, with alpha only if some pixel is not opaque, read from the picture's own pixels.
fn true_color(pixels: &Pixels) -> Image<'_> {
    let opaque = pixels.rgba().as_chunks::<4>().0.iter().all(|&[.., alpha]| alpha == 255);
    let (color_type, channels) = if opaque { (RGB, 3) } else { (RGBA, 4) };
    let samples = Cow::Borrowed(pixels.rgba());
    let (width, height) = (pixels.width(), pixels.height());
    Image { width, height, color_type, depth: 8, channels, stored: 4, samples, palette: Vec::new(), alphas: Vec::new() }
}

/// The entries of a palette, `depth` bits to a pixel.
fn indexed(picture: Indexed, depth: u8) -> Image<'static> {
    // The entries before the see-through one are opaque, and those after it need no alpha.
    let alphas = picture.transparent.map_or_else(Vec::new, |entry| std::iter::repeat_n(255, usize::from(entry)).chain([0]).collect());
    Image {
        width: picture.width,
        height: picture.height,
        color_type: PALETTE,
        depth,
        channels: 1,
        stored: 1,
        samples: Cow::Owned(picture.indices),
        palette: picture.palette.concat(),
        alphas,
    }
}

/// The signature, then `IHDR`, the palette, `pHYs`, `IDAT` and `IEND`.
fn file(image: &Image<'_>, (across, down): (f64, f64), interlace: bool) -> Result<Vec<u8>, PictureError> {
    let mut out = SIGNATURE.to_vec();
    chunk::push(&mut out, *b"IHDR", &header(image, interlace))?;
    if image.color_type == PALETTE {
        chunk::push(&mut out, *b"PLTE", &image.palette)?;
    }
    if !image.alphas.is_empty() {
        chunk::push(&mut out, *b"tRNS", &image.alphas)?;
    }
    // Pixels to the unit across and down, then the unit: 1 is the metre.
    let size: Vec<u8> = [pixels_per_metre(across), pixels_per_metre(down)].into_iter().flat_map(u32::to_be_bytes).chain([1]).collect();
    chunk::push(&mut out, *b"pHYs", &size)?;
    compressed(image, interlace, &mut out).map_err(|error| PictureError::Refused(format!("the picture could not be compressed: {error}")))?;
    chunk::push(&mut out, *b"IEND", &[])?;
    Ok(out)
}

/// The data of `IHDR`: the sides, the depth, the colour type, deflate, the one set of filters and the way the rows run.
fn header(image: &Image<'_>, interlace: bool) -> Vec<u8> {
    let sides = [image.width, image.height].into_iter().flat_map(u32::to_be_bytes);
    sides.chain([image.depth, image.color_type, 0, 0, u8::from(interlace)]).collect()
}

/// Appends the `IDAT` chunks to `file`: the rows as a zlib stream, compressed as they are made.
fn compressed(image: &Image<'_>, interlace: bool, file: &mut Vec<u8>) -> io::Result<()> {
    let mut encoder = ZlibEncoder::new(Idat::new(file), Compression::default());
    scanlines(image, interlace, &mut encoder)?;
    encoder.finish()?.finish()
}

/// Writes each row of the picture, or of each of its seven passes, behind the byte that names its filter, one row at a time.
fn scanlines(image: &Image<'_>, interlace: bool, out: &mut impl Write) -> io::Result<()> {
    for pass in passes(image.width as usize, image.height as usize, interlace) {
        rows(image, &pass, out)?;
    }
    Ok(())
}

/// The rows of one pass: it holds the row, the row above it and the bytes that are written.
fn rows(image: &Image<'_>, pass: &Pass, out: &mut impl Write) -> io::Result<()> {
    let stride = (image.width as usize * image.stored).max(1);
    let bytes = pass.width * image.channels;
    let (mut line, mut above, mut written) = (Vec::with_capacity(bytes), vec![0; bytes], Vec::with_capacity(bytes + 1));
    for row in image.samples.chunks_exact(stride).skip(pass.top).step_by(pass.down) {
        pass.line(row, image.stored, image.channels, &mut line);
        if image.color_type == PALETTE {
            // The format advises no filter for a palette.
            written.clear();
            written.push(0);
            pack(&line, image.depth, &mut written);
        } else {
            filtered(&line, &above, image.channels, &mut written);
            std::mem::swap(&mut line, &mut above);
        }
        out.write_all(&written)?;
    }
    Ok(())
}

/// Makes `out` the filter that leaves the smallest differences and then what it writes for `row`, `step` bytes to a pixel.
fn filtered(row: &[u8], above: &[u8], step: usize, out: &mut Vec<u8>) {
    let best = (0..5).min_by_key(|&filter| {
        apply(filter, row, above, step, out);
        cost(out.get(1..).unwrap_or_default())
    });
    apply(best.unwrap_or(0), row, above, step, out);
}

/// Makes `line` the number `filter` and what it writes for a row: each byte less what the filter predicts from the bytes to the
/// left, above, and above to the left.
fn apply(filter: u8, row: &[u8], above: &[u8], step: usize, line: &mut Vec<u8>) {
    let lefts = std::iter::repeat_n(0, step).chain(row.iter().copied());
    let corners = std::iter::repeat_n(0, step).chain(above.iter().copied());
    let around = row.iter().zip(lefts).zip(above).zip(corners);
    line.clear();
    line.push(filter);
    line.extend(around.map(|(((&byte, left), &up), corner)| byte.wrapping_sub(predict(filter, left, up, corner))));
}

fn predict(filter: u8, left: u8, above: u8, corner: u8) -> u8 {
    match filter {
        1 => left,
        2 => above,
        3 => left.midpoint(above),
        4 => paeth(left, above, corner),
        _ => 0,
    }
}

/// The one of the three that is nearest to `left + above - corner`, in that order at a tie.
fn paeth(left: u8, above: u8, corner: u8) -> u8 {
    let from_left = above.abs_diff(corner);
    let from_above = left.abs_diff(corner);
    let from_corner = (u16::from(left) + u16::from(above)).abs_diff(2 * u16::from(corner));
    if from_left <= from_above && u16::from(from_left) <= from_corner {
        left
    } else if u16::from(from_above) <= from_corner {
        above
    } else {
        corner
    }
}

/// The sum of a filtered row's bytes, each read as a signed number, without its sign.
fn cost(line: &[u8]) -> u64 {
    line.iter().map(|&byte| u64::from(byte.cast_signed().unsigned_abs())).sum()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/picture/src/write/png/tests.rs"]
mod tests;
