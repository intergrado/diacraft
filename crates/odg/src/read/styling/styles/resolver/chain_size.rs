//! What a chain of styles gives the size of its letters: a length, or a share of the size around the words.

/// What the chain of a style gives the size of its letters: a length, in inches, or, for a chain of percentages that ends in none, the product of their shares.
#[derive(Clone, Copy)]
pub(super) enum ChainSize {
    Length(f64),
    Share(f64),
}

impl ChainSize {
    /// The size times `factor`.
    pub(super) fn times(self, factor: f64) -> ChainSize {
        match self {
            ChainSize::Length(inches) => ChainSize::Length(inches * factor),
            ChainSize::Share(share) => ChainSize::Share(share * factor),
        }
    }

    /// The size, in inches, where `base` is the size that stands around the words.
    pub(super) fn over(self, base: f64) -> f64 {
        match self {
            ChainSize::Length(inches) => inches,
            ChainSize::Share(share) => base * share,
        }
    }
}
