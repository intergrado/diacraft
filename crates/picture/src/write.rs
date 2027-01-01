//! The writers of the raster file types: each turns pixels into the bytes of a file.

mod bmp;
mod chunk;
mod gif;
mod jpeg;
mod png;
mod tiff;

pub use self::bmp::bmp;
pub use self::gif::gif;
pub use self::jpeg::jpeg;
pub use self::png::png;
pub use self::tiff::tiff;

use crate::{Choices, Common, PictureError, Pixels, stage};

/// Lays `pixels` out by `common`, then writes it as `choices` asks. The see-through colour of `common` counts for PNG and GIF only:
/// the other types have no see-through pixel, so the background shows. A Bi-level PNG takes black or white alone; see
/// [`Choices::check_see_through`].
///
/// # Errors
///
/// [`PictureError::Refused`] for choices the file type does not offer, before anything is written, and whatever the writer refuses.
pub fn picture(pixels: Pixels, common: &Common, choices: &Choices) -> Result<Vec<u8>, PictureError> {
    choices.check()?;
    let common = match choices {
        Choices::Png(_) | Choices::Gif(_) => *common,
        Choices::Jpeg(_) | Choices::Tiff(_) | Choices::Bmp(_) => Common { transparent_color: None, ..*common },
    };
    let staged = stage(pixels, &common);
    match choices {
        Choices::Png(choices) => png(&staged, choices),
        Choices::Gif(choices) => gif(&staged, choices),
        Choices::Tiff(choices) => tiff(&staged, choices),
        Choices::Bmp(choices) => bmp(&staged, choices),
        Choices::Jpeg(choices) => jpeg(&staged, choices),
    }
}
