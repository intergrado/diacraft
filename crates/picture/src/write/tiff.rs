//! The writer of TIFF files: strips of bi-level, grey or 24-bit samples in one of six compressions.

mod directory;
mod fax;
mod packbits;
mod samples;
mod strips;

use self::directory::file;
use self::samples::samples;
use crate::{Choices, PictureError, Pixels, TiffChoices};

/// The bytes of a TIFF file of `pixels`, as `choices` asks: little-endian, the resolution in inches, and no alpha, no date
/// and no program name, so the same picture gives the same bytes.
///
/// # Errors
///
/// A choice the dialog does not offer or the compression cannot take, or a file past 4 GiB.
pub fn tiff(pixels: &Pixels, choices: &TiffChoices) -> Result<Vec<u8>, PictureError> {
    Choices::Tiff(*choices).check()?;
    file(&samples(pixels, choices.color, choices.reduction), choices.compression, pixels.ppi())
}
