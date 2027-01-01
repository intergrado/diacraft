//! The writer of GIF files: one frame of at most 256 colours, plain or interlaced.

mod rows;

use ::gif::{Encoder, EncodingError, Frame};

use self::rows::interlace;
use crate::{Choices, ColorFormat, GifChoices, PictureError, Pixels, reduce};

/// The bytes of a GIF file of `pixels`, as `choices` asks: one frame, its see-through entry in the control block, and no
/// comment.
///
/// # Errors
///
/// A choice the dialog does not offer, or a side a GIF cannot hold.
pub fn gif(pixels: &Pixels, choices: &GifChoices) -> Result<Vec<u8>, PictureError> {
    Choices::Gif(*choices).check()?;
    let (width, height) = (side(pixels.width())?, side(pixels.height())?);
    let mut reduced = reduce(pixels, ColorFormat::Color256, choices.reduction);
    // The `gif` crate writes the flag of an interlaced frame and takes the rows as they are given.
    if choices.interlace {
        interlace(&mut reduced.indices, width);
    }
    let buffer = reduced.indices.into();
    let frame = Frame { width, height, transparent: reduced.transparent, interlaced: choices.interlace, buffer, ..Frame::default() };
    file(&frame, reduced.palette.as_flattened()).map_err(|error| PictureError::Refused(format!("the GIF cannot be written: {error}")))
}

/// The file of one frame, its colours in the global table.
fn file(frame: &Frame<'_>, palette: &[u8]) -> Result<Vec<u8>, EncodingError> {
    let mut encoder = Encoder::new(Vec::new(), frame.width, frame.height, palette)?;
    encoder.write_frame(frame)?;
    encoder.into_inner()
}

/// A side as a GIF holds it, in 16 bits.
fn side(pixels: u32) -> Result<u16, PictureError> {
    u16::try_from(pixels).map_err(|_| PictureError::Refused(format!("a side of a GIF is at most 65,535 pixels, not {pixels}")))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/picture/src/write/gif/tests.rs"]
mod tests;
