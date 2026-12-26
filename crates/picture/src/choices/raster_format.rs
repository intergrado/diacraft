//! The raster file types.

/// A raster file type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterFormat {
    /// PNG.
    Png,
    /// JPG.
    Jpeg,
    /// GIF.
    Gif,
    /// TIFF.
    Tiff,
    /// BMP.
    Bmp,
}
