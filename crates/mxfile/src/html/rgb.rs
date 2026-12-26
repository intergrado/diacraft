//! A colour a label gives a run: red, green and blue, 0 to 255 each, and how opaque the colour is.

/// A colour a label gives a run: red, green and blue, 0 to 255 each, and its opacity (255 is opaque, 0 draws nothing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Opacity.
    pub a: u8,
}

impl Rgb {
    /// The opaque colour with these three parts.
    pub fn new(r: u8, g: u8, b: u8) -> Rgb {
        Rgb { r, g, b, a: 255 }
    }
}
