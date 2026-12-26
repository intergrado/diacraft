//! The choices of TIFF Output Options.

use super::refuse_unless_offered;
use crate::{ColorFormat, Field, PictureError, Reduction, TiffCompression};

/// The choices of a TIFF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TiffChoices {
    /// The compression of the pixels.
    pub compression: TiffCompression,
    /// The colour format.
    pub color: ColorFormat,
    /// How the colours are made fewer.
    pub reduction: Reduction,
}

impl TiffChoices {
    /// The compressions a dialog lists.
    pub fn compressions() -> &'static [TiffCompression] {
        use TiffCompression::{Group3, Group4, Lzw, ModifiedHuffman, None, Packbits};
        &[None, Group3, Packbits, Group4, Lzw, ModifiedHuffman]
    }

    /// The colour formats a dialog lists.
    pub fn color_formats() -> &'static [ColorFormat] {
        &[ColorFormat::Bilevel, ColorFormat::True24, ColorFormat::Gray16, ColorFormat::Gray256]
    }

    /// The colour reductions a dialog lists.
    pub fn reductions() -> &'static [Reduction] {
        &[Reduction::None, Reduction::Diffusion, Reduction::Halftone]
    }

    pub(super) fn settle(mut self, changed: Field) -> Self {
        match changed {
            Field::Compression if self.compression.is_fax() => self.color = ColorFormat::Bilevel,
            Field::ColorFormat if self.compression.is_fax() && self.color != ColorFormat::Bilevel => {
                self.compression = TiffCompression::None;
            }
            _ => {}
        }
        self
    }

    pub(super) fn check(self) -> Result<(), PictureError> {
        refuse_unless_offered(Self::color_formats(), &self.color, "TIFF does not offer this color format")?;
        refuse_unless_offered(Self::reductions(), &self.reduction, "TIFF does not offer this color reduction")?;
        if self.compression.is_fax() && self.color != ColorFormat::Bilevel {
            let why = "Group 3, Group 4 and Modified Huffman compression take Bi-level color only";
            return Err(PictureError::Refused(why.to_owned()));
        }
        Ok(())
    }
}

impl Default for TiffChoices {
    fn default() -> Self {
        Self { compression: TiffCompression::None, color: ColorFormat::True24, reduction: Reduction::None }
    }
}
