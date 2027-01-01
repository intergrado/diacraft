//! The writer of JPG files: baseline or progressive, in RGB or YCC color, grays or CMYK.
//!
//! Adapted from VectorCraft's `jpeg.rs`; `docs/provenance.md` says where it stands, what was kept and what changed.

mod cmyk;

use ::jpeg_encoder::{Encoder, ImageBuffer, JpegColorType, PixelDensity, PixelDensityUnit, SamplingFactor, rgb_to_ycbcr};

use crate::{Choices, JpegChoices, JpegColor, JpegOperation, PictureError, Pixels};

/// The picture as the encoder takes it, a row at a time: nothing of it is copied but the row the encoder asks for.
struct Rows<'a> {
    pixels: &'a Pixels,
    color: JpegColor,
    /// The sides of `pixels`, as a JPG holds them.
    width: u16,
    height: u16,
}

impl ImageBuffer for Rows<'_> {
    fn get_jpeg_color_type(&self) -> JpegColorType {
        match self.color {
            JpegColor::Rgb | JpegColor::Ycc => JpegColorType::Ycbcr,
            JpegColor::Gray => JpegColorType::Luma,
            JpegColor::Cmyk => JpegColorType::Cmyk,
        }
    }

    fn width(&self) -> u16 {
        self.width
    }

    fn height(&self) -> u16 {
        self.height
    }

    /// Adds the samples of row `y` to the buffers of the components.
    fn fill_buffers(&self, y: u16, buffers: &mut [Vec<u8>; 4]) {
        let width = usize::from(self.width).max(1);
        let row = self.pixels.rgba().as_chunks::<4>().0.chunks_exact(width).nth(usize::from(y)).unwrap_or_default();
        let [first, second, third, fourth] = buffers;
        for &quad in row {
            let [red, green, blue, _] = quad;
            match self.color {
                JpegColor::Rgb | JpegColor::Ycc => {
                    let (light, blue_difference, red_difference) = rgb_to_ycbcr(red, green, blue);
                    first.push(light);
                    second.push(blue_difference);
                    third.push(red_difference);
                }
                JpegColor::Gray => first.push(Pixels::lightness(quad)),
                JpegColor::Cmyk => {
                    // An Adobe file holds the ink amounts inverted.
                    let [cyan, magenta, yellow, black] = cmyk::inks(quad).map(|ink| u8::MAX - ink);
                    first.push(cyan);
                    second.push(magenta);
                    third.push(yellow);
                    fourth.push(black);
                }
            }
        }
    }
}

/// The bytes of a JPG file of `pixels`, as `choices` asks.
///
/// A JPG has no see-through pixel: each pixel shows the colour it holds (the picture lies on its background before it comes here).
/// RGB color keeps the colour at full resolution and YCC halves it each way. Grayscale has one component and CMYK color four, with
/// the Adobe mark and the resolution in an Exif segment. The Huffman tables are made for the picture, and nothing that depends on
/// the time or the program goes in.
///
/// # Errors
///
/// A choice that JPG does not offer, or a side that a JPG cannot hold.
pub fn jpeg(pixels: &Pixels, choices: &JpegChoices) -> Result<Vec<u8>, PictureError> {
    Choices::Jpeg(*choices).check()?;
    let (width, height) = (side(pixels.width())?, side(pixels.height())?);
    let density = dots(pixels.ppi());
    let mut out = Vec::new();
    // 0 is the dialog's least and 1 the encoder's.
    let mut encoder = Encoder::new(&mut out, choices.quality.max(1));
    encoder.set_density(PixelDensity { density, unit: PixelDensityUnit::Inches });
    encoder.set_optimized_huffman_tables(true);
    encoder.set_sampling_factor(if choices.color == JpegColor::Ycc { SamplingFactor::F_2_2 } else { SamplingFactor::F_1_1 });
    encoder.set_progressive(choices.operation == JpegOperation::Progressive);
    let rows = Rows { pixels, color: choices.color, width, height };
    encoder.encode_image(rows).map_err(|error| PictureError::Refused(format!("the JPG cannot be written: {error}")))?;
    if choices.color == JpegColor::Cmyk {
        cmyk::relabel(&mut out, density);
    }
    Ok(out)
}

/// A side as a JPG holds it, in 16 bits.
fn side(pixels: u32) -> Result<u16, PictureError> {
    u16::try_from(pixels).map_err(|_| PictureError::Refused(format!("a side of a JPG is at most 65,535 pixels, not {pixels}")))
}

/// The resolution in whole pixels to the inch, across and down.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a resolution is 1 to 65,535 pixels to the inch")]
fn dots((across, down): (f64, f64)) -> (u16, u16) {
    (across.round() as u16, down.round() as u16)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/picture/src/write/jpeg/tests.rs"]
mod tests;
