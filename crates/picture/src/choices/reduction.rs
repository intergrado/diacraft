//! The ways of making a picture's colours fewer.

/// How a picture's colours are made fewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reduction {
    /// The nearest colour of a fixed list.
    None,
    /// A list made from the picture, the nearest colour, no dots.
    Adaptive,
    /// The fixed list, the error spread to the next pixels.
    Diffusion,
    /// The fixed list with an ordered pattern.
    Halftone,
}
