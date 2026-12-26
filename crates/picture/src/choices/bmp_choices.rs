//! The choices of BMP Output Options.

use super::{adapt_few_colors, refuse_unless_offered};
use crate::{ColorFormat, Field, PictureError, Reduction};

/// The choices of a BMP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmpChoices {
    /// The pixels coded as run lengths.
    pub run_lengths: bool,
    /// The colour format.
    pub color: ColorFormat,
    /// How the colours are made fewer.
    pub reduction: Reduction,
}

impl BmpChoices {
    /// The colour formats a dialog lists.
    pub fn color_formats() -> &'static [ColorFormat] {
        use ColorFormat::{Bilevel, Color16, Color256, High16, True24};
        &[Bilevel, Color16, Color256, High16, True24]
    }

    /// The colour reductions a dialog lists.
    pub fn reductions() -> &'static [Reduction] {
        &[Reduction::None, Reduction::Adaptive, Reduction::Halftone]
    }

    pub(super) fn settle(mut self, changed: Field) -> Self {
        match changed {
            Field::Compression if self.run_lengths && !Self::takes_run_lengths(self.color) => {
                self.color = ColorFormat::Color256;
                adapt_few_colors(self.color, &mut self.reduction);
            }
            Field::ColorFormat => {
                self.run_lengths &= Self::takes_run_lengths(self.color);
                adapt_few_colors(self.color, &mut self.reduction);
            }
            _ => {}
        }
        self
    }

    pub(super) fn check(self) -> Result<(), PictureError> {
        refuse_unless_offered(Self::color_formats(), &self.color, "BMP does not offer this color format")?;
        refuse_unless_offered(Self::reductions(), &self.reduction, "BMP does not offer this color reduction")?;
        if self.run_lengths && !Self::takes_run_lengths(self.color) {
            let why = "run-length compression takes 16 color or 256 color only";
            return Err(PictureError::Refused(why.to_owned()));
        }
        Ok(())
    }

    /// Run lengths exist for pixels of 4 and 8 bits only.
    fn takes_run_lengths(color: ColorFormat) -> bool {
        matches!(color, ColorFormat::Color16 | ColorFormat::Color256)
    }
}

impl Default for BmpChoices {
    fn default() -> Self {
        Self { run_lengths: false, color: ColorFormat::True24, reduction: Reduction::None }
    }
}
