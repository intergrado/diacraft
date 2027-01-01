//! Where the stops of a linear gradient are written.

/// Where a linear gradient is written: the direction of its bands in the shape's own frame, and how its places move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Laid {
    /// The angle, in radians clockwise from the right.
    pub bands: f64,
    /// How many times the places move toward the middle for the box of the shape itself.
    pub squeeze: f64,
    /// How much longer than the shape's own the gradient is in the box another program lays it in.
    pub longer: f64,
    /// The way from the middle of that box to the middle of the shape's, along the gradient, as a share of its length there.
    pub shift: f64,
}

impl Laid {
    /// The place that a stop of the cells at `at` is written at.
    pub(crate) fn place(self, at: f64) -> f64 {
        0.5 + self.shift + (at - 0.5) / (self.squeeze * self.longer)
    }

    /// The same without what the other program's box asks: the places stay those of the shape's own box.
    pub(crate) fn unmoved(self) -> Laid {
        Laid { longer: 1.0, shift: 0.0, ..self }
    }
}
