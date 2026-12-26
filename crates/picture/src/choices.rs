//! The choices of a picture export, as the output options dialogs hold them.

mod bmp_choices;
mod color_format;
mod common;
mod field;
mod gif_choices;
mod jpeg_choices;
mod jpeg_color;
mod jpeg_operation;
mod png_choices;
mod raster_format;
mod reduction;
mod rotation;
mod tiff_choices;
mod tiff_compression;

pub use bmp_choices::BmpChoices;
pub use color_format::ColorFormat;
pub use common::Common;
pub use field::Field;
pub use gif_choices::GifChoices;
pub use jpeg_choices::JpegChoices;
pub use jpeg_color::JpegColor;
pub use jpeg_operation::JpegOperation;
pub use png_choices::PngChoices;
pub use raster_format::RasterFormat;
pub use reduction::Reduction;
pub use rotation::Rotation;
pub use tiff_choices::TiffChoices;
pub use tiff_compression::TiffCompression;

use crate::PictureError;

/// The choices of one file type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choices {
    /// PNG Output Options.
    Png(PngChoices),
    /// GIF Output Options.
    Gif(GifChoices),
    /// TIFF Output Options.
    Tiff(TiffChoices),
    /// BMP Output Options.
    Bmp(BmpChoices),
    /// JPG Output Options.
    Jpeg(JpegChoices),
}

impl Choices {
    /// The first state of a file type's dialog.
    pub fn first(format: RasterFormat) -> Self {
        match format {
            RasterFormat::Png => Choices::Png(PngChoices::default()),
            RasterFormat::Jpeg => Choices::Jpeg(JpegChoices::default()),
            RasterFormat::Gif => Choices::Gif(GifChoices::default()),
            RasterFormat::Tiff => Choices::Tiff(TiffChoices::default()),
            RasterFormat::Bmp => Choices::Bmp(BmpChoices::default()),
        }
    }

    /// The choices after `changed` was changed: one choice turns another, as a dialog shows it.
    ///
    /// * A color format of 1, 4 or 8 bits just chosen with reduction None gives Adaptive, where the type offers it.
    /// * TIFF's Group 3, Group 4 and Modified Huffman compression turn the color format to Bi-level.
    /// * BMP's run lengths turn any format but 16 color and 256 color to 256 color.
    /// * A color format the compression cannot take, chosen while it is on, puts the compression back to None.
    #[must_use]
    pub fn settle(self, changed: Field) -> Self {
        match self {
            Choices::Png(png) => Choices::Png(png.settle(changed)),
            Choices::Tiff(tiff) => Choices::Tiff(tiff.settle(changed)),
            Choices::Bmp(bmp) => Choices::Bmp(bmp.settle(changed)),
            Choices::Gif(_) | Choices::Jpeg(_) => self,
        }
    }

    /// Refuses in words a choice the type or the other choices do not allow.
    ///
    /// # Errors
    ///
    /// The choice that is not allowed.
    pub fn check(&self) -> Result<(), PictureError> {
        match self {
            Choices::Png(png) => png.check(),
            Choices::Gif(gif) => gif.check(),
            Choices::Tiff(tiff) => tiff.check(),
            Choices::Bmp(bmp) => bmp.check(),
            Choices::Jpeg(jpeg) => jpeg.check(),
        }
    }

    /// Refuses in words a see-through color that these choices cannot show: a Bi-level PNG takes black or white only, and with
    /// any other color it is written without a see-through entry. [`crate::write::picture`] writes it so; a dialog or a program
    /// calls this to say why.
    ///
    /// # Errors
    ///
    /// The color is not shown.
    pub fn check_see_through(&self, transparent_color: Option<[u8; 3]>) -> Result<(), PictureError> {
        match (self, transparent_color) {
            (Choices::Png(png), Some(color)) if !png.color.shows_see_through(color) => {
                Err(PictureError::Refused("a Bi-level PNG takes black or white as its see-through color only".to_owned()))
            }
            _ => Ok(()),
        }
    }

    /// The file type these choices are of.
    pub fn format(&self) -> RasterFormat {
        match self {
            Choices::Png(_) => RasterFormat::Png,
            Choices::Jpeg(_) => RasterFormat::Jpeg,
            Choices::Gif(_) => RasterFormat::Gif,
            Choices::Tiff(_) => RasterFormat::Tiff,
            Choices::Bmp(_) => RasterFormat::Bmp,
        }
    }
}

/// Refuses in `words` a value that is not in the list `offered`.
fn refuse_unless_offered<T: PartialEq>(offered: &[T], value: &T, words: &str) -> Result<(), PictureError> {
    if offered.contains(value) { Ok(()) } else { Err(PictureError::Refused(words.to_owned())) }
}

/// A format of 1, 4 or 8 bits that was just chosen with no reduction gets the adaptive one.
fn adapt_few_colors(color: ColorFormat, reduction: &mut Reduction) {
    if color.bits() <= 8 && *reduction == Reduction::None {
        *reduction = Reduction::Adaptive;
    }
}
