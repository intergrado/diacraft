//! The choices of JPG Output Options.

use crate::{JpegColor, JpegOperation, PictureError};

/// The choices of a JPG.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JpegChoices {
    /// Baseline or progressive.
    pub operation: JpegOperation,
    /// The colour format.
    pub color: JpegColor,
    /// The quality, 0 to 100.
    pub quality: u8,
}

impl JpegChoices {
    /// The operations a dialog lists.
    pub fn operations() -> &'static [JpegOperation] {
        &[JpegOperation::Baseline, JpegOperation::Progressive]
    }

    /// The colour formats a dialog lists.
    pub fn color_formats() -> &'static [JpegColor] {
        &[JpegColor::Rgb, JpegColor::Ycc, JpegColor::Gray, JpegColor::Cmyk]
    }

    pub(super) fn check(self) -> Result<(), PictureError> {
        if self.quality > 100 {
            return Err(PictureError::Refused("JPG quality is 0 to 100".to_owned()));
        }
        Ok(())
    }
}

impl Default for JpegChoices {
    fn default() -> Self {
        Self { operation: JpegOperation::Baseline, color: JpegColor::Rgb, quality: 75 }
    }
}
