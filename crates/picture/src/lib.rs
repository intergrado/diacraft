//! DiaCraft pictures: pixels in, and the choices of a picture export turned into a raster file.
//!
//! * **Pixels** are [`Pixels`]: straight-alpha RGBA with a resolution, within the renderer's bounds.
//! * **Choices** are [`Choices`], one variant for each file type, and [`Common`], which all the types share.
//! * **Writers** are in [`write`](mod@write): one for each file type, over the pixels and its choices.
//! * **No DiaCraft type**: any crate may use it.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod write;

mod choices;
mod error;
mod palette;
mod pixels;
mod size_plan;
mod stage;

pub use choices::{
    BmpChoices, Choices, ColorFormat, Common, Field, GifChoices, JpegChoices, JpegColor, JpegOperation, PngChoices, RasterFormat, Reduction,
    Rotation, TiffChoices, TiffCompression,
};
pub use error::PictureError;
pub use palette::{Indexed, reduce};
pub use pixels::{MAX_PIXELS, MAX_SIDE, Pixels};
pub use size_plan::{DrawingBox, Resolution, Size, SizePlan, SizeUnit};
pub use stage::stage;

pub(crate) use palette::reduce_opaque;
