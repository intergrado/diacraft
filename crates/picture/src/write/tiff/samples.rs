//! The samples of a TIFF: each pixel as its colour format holds it, packed into rows that are made one at a time.

use std::ops::Range;

use crate::{ColorFormat, Pixels, Reduction, reduce_opaque};

/// The values of the photometric interpretation field.
const WHITE_IS_ZERO: u16 = 0;
const BLACK_IS_ZERO: u16 = 1;
const RGB: u16 = 2;

/// A picture as the rows of a TIFF hold it.
pub(super) struct Samples<'a> {
    /// The pixels across and down.
    pub(super) size: (u32, u32),
    /// The bits of a sample.
    pub(super) bits: u16,
    /// The samples of a pixel.
    pub(super) channels: u16,
    /// What the samples mean: the value of the photometric interpretation field.
    pub(super) photometric: u16,
    /// The bytes of a row.
    pub(super) row_bytes: usize,
    source: Source<'a>,
}

/// What the rows are made from: the picture itself, or a level to each pixel, the one working copy of it.
enum Source<'a> {
    Colours(&'a Pixels),
    Levels(Vec<u8>),
}

impl Samples<'_> {
    /// The rows `rows` of the picture, each from its own byte, made as they are asked for.
    pub(super) fn rows(&self, rows: Range<u32>) -> impl Iterator<Item = Vec<u8>> + '_ {
        rows.map(|y| self.row(y as usize))
    }

    /// Row `y` as the file holds it.
    fn row(&self, y: usize) -> Vec<u8> {
        let width = (self.size.0 as usize).max(1);
        match &self.source {
            // 24-bit color: a TIFF here has no alpha.
            Source::Colours(pixels) => {
                let row = pixels.rgba().as_chunks::<4>().0.chunks_exact(width).nth(y).unwrap_or_default();
                row.iter().flat_map(|&[red, green, blue, _]| [red, green, blue]).collect()
            }
            Source::Levels(levels) => {
                let row = levels.chunks_exact(width).nth(y).unwrap_or_default();
                if self.bits == 8 { row.to_vec() } else { packed(row, row.len(), usize::from(self.bits)) }
            }
        }
    }
}

/// The samples of `pixels` in `color`, its greys and its black and white made by `reduction`.
pub(super) fn samples(pixels: &Pixels, color: ColorFormat, reduction: Reduction) -> Samples<'_> {
    // A TIFF has no see-through pixel: each keeps its own colour.
    let levels = || reduce_opaque(pixels, color, reduction).indices;
    let (bits, channels, photometric, source): (u16, u16, u16, Source<'_>) = match color {
        // White is 0, as the fax compressions have it: a set bit is black, the first of the two entries.
        ColorFormat::Bilevel => {
            let mut ink = levels();
            ink.iter_mut().for_each(|level| *level = u8::from(*level == 0));
            (1, 1, WHITE_IS_ZERO, Source::Levels(ink))
        }
        ColorFormat::Gray16 => (4, 1, BLACK_IS_ZERO, Source::Levels(levels())),
        ColorFormat::Gray256 => (8, 1, BLACK_IS_ZERO, Source::Levels(levels())),
        // 24-bit color: `Choices::check` lets no other format through.
        ColorFormat::True24 | ColorFormat::Color16 | ColorFormat::Color256 | ColorFormat::High16 => (8, 3, RGB, Source::Colours(pixels)),
    };
    let size = (pixels.width(), pixels.height());
    let across = usize::try_from(size.0).unwrap_or(usize::MAX).saturating_mul(usize::from(channels));
    let row_bytes = across.saturating_mul(usize::from(bits)).div_ceil(8);
    Samples { size, bits, channels, photometric, row_bytes, source }
}

/// Samples of 1 or 4 bits, `across` to a row, packed into bytes, the first in the highest bits; each row starts on a byte.
fn packed(values: &[u8], across: usize, bits: usize) -> Vec<u8> {
    let bits = bits.clamp(1, 8);
    let byte = |group: &[u8]| group.iter().enumerate().fold(0_u8, |byte, (n, &value)| byte | (value << (8 - bits * (n + 1))));
    values.chunks(across.max(1)).flat_map(|row| row.chunks(8 / bits).map(byte)).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/tiff/samples/tests.rs"]
mod tests;
