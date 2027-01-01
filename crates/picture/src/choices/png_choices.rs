//! The choices of PNG Output Options.

use super::{adapt_few_colors, refuse_unless_offered};
use crate::{ColorFormat, Field, PictureError, Reduction};

/// The choices of a PNG.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PngChoices {
    /// Written in seven passes.
    pub interlace: bool,
    /// The colour format.
    pub color: ColorFormat,
    /// How the colours are made fewer.
    pub reduction: Reduction,
}

impl PngChoices {
    /// The colour formats a dialog lists.
    pub fn color_formats() -> &'static [ColorFormat] {
        &[ColorFormat::Bilevel, ColorFormat::Color16, ColorFormat::Color256, ColorFormat::True24]
    }

    /// The colour reductions a dialog lists.
    pub fn reductions() -> &'static [Reduction] {
        &[Reduction::None, Reduction::Adaptive, Reduction::Diffusion, Reduction::Halftone]
    }

    pub(super) fn settle(mut self, changed: Field) -> Self {
        if changed == Field::ColorFormat {
            adapt_few_colors(self.color, &mut self.reduction);
        }
        self
    }

    pub(super) fn check(self) -> Result<(), PictureError> {
        refuse_unless_offered(Self::color_formats(), &self.color, "PNG does not offer this color format")?;
        refuse_unless_offered(Self::reductions(), &self.reduction, "PNG does not offer this color reduction")
    }
}

impl Default for PngChoices {
    fn default() -> Self {
        Self { interlace: true, color: ColorFormat::True24, reduction: Reduction::None }
    }
}
