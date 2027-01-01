//! The pixels of a picture.

use crate::PictureError;

/// The longest side of a picture, in pixels: the renderer's own bound.
pub const MAX_SIDE: u32 = 16_384;

/// The most pixels of a picture, 64 million: the renderer's own bound.
pub const MAX_PIXELS: u64 = 64 * 1024 * 1024;

/// The resolutions a picture may have, in pixels to the inch.
const RESOLUTION: std::ops::RangeInclusive<f64> = 1.0..=65_535.0;

/// A picture as pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Pixels {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
    pub(crate) ppi: (f64, f64),
}

impl Pixels {
    /// The picture of `rgba`.
    ///
    /// # Errors
    ///
    /// The size, the length of `rgba` or the resolution is refused.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>, ppi: (f64, f64)) -> Result<Self, PictureError> {
        let bytes = Self::check_size(width, height)?;
        if rgba.len() != bytes {
            let why = format!("a picture of {width} by {height} pixels takes {bytes} bytes, not {}", rgba.len());
            return Err(PictureError::Refused(why));
        }
        if !RESOLUTION.contains(&ppi.0) || !RESOLUTION.contains(&ppi.1) {
            return Err(PictureError::Refused("a resolution is 1 to 65,535 pixels to the inch".to_owned()));
        }
        Ok(Self { width, height, rgba, ppi })
    }

    /// The bytes a picture of this size takes.
    ///
    /// # Errors
    ///
    /// A side is 0 or past [`MAX_SIDE`], or the picture holds more than [`MAX_PIXELS`].
    pub fn check_size(width: u32, height: u32) -> Result<usize, PictureError> {
        let side = 1..=MAX_SIDE;
        if !side.contains(&width) || !side.contains(&height) {
            let why = format!("a side of a picture is 1 to 16,384 pixels, not {width} by {height}");
            return Err(PictureError::Refused(why));
        }
        let pixels = u64::from(width) * u64::from(height);
        let bytes = usize::try_from(pixels * 4).ok().filter(|_| pixels <= MAX_PIXELS);
        bytes.ok_or_else(|| PictureError::Refused(format!("a picture holds at most 67,108,864 pixels, not {width} by {height}")))
    }

    /// The width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The pixels: straight alpha, 8 bits a channel, rows from the top.
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// The resolution, in pixels to the inch, across and down.
    pub fn ppi(&self) -> (f64, f64) {
        self.ppi
    }

    /// The grey of the lightness of a pixel: 299 parts red, 587 green and 114 blue in 1,000.
    pub(crate) fn lightness([r, g, b, _]: [u8; 4]) -> u8 {
        let light = (299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b) + 500) / 1_000;
        u8::try_from(light).unwrap_or(u8::MAX)
    }
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/picture/src/pixels/kani_proofs.rs"]
mod kani_proofs;
