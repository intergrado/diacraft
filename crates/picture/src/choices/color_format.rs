//! The colour formats of a picture.

/// How many colours a picture has, and of what kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorFormat {
    /// Black and white, 1 bit.
    Bilevel,
    /// 16 colours, 4 bits.
    Color16,
    /// 256 colours, 8 bits.
    Color256,
    /// 16-bit colour.
    High16,
    /// 24-bit colour.
    True24,
    /// 16 greys, 4 bits.
    Gray16,
    /// 256 greys, 8 bits.
    Gray256,
}

impl ColorFormat {
    /// The bits of a pixel.
    pub fn bits(self) -> u8 {
        match self {
            ColorFormat::Bilevel => 1,
            ColorFormat::Color16 | ColorFormat::Gray16 => 4,
            ColorFormat::Color256 | ColorFormat::Gray256 => 8,
            ColorFormat::High16 => 16,
            ColorFormat::True24 => 24,
        }
    }

    /// Whether a picture of this format can show `color` as its see-through one. Bi-level holds black and white only: an entry
    /// for any other color would take every pixel of black, or of white, with it.
    pub(crate) fn shows_see_through(self, color: [u8; 3]) -> bool {
        self != ColorFormat::Bilevel || matches!(color, [0, 0, 0] | [255, 255, 255])
    }
}
