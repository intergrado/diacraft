//! The colour formats of a JPG.

/// The colour components of a JPG.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JpegColor {
    /// Red, green and blue.
    Rgb,
    /// Lightness and two colour differences.
    Ycc,
    /// Greys.
    Gray,
    /// Cyan, magenta, yellow and black.
    Cmyk,
}
