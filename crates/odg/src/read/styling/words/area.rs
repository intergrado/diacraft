//! The formulas of the first rectangle of `draw:text-areas` on a custom shape.

/// The first rectangle of `draw:text-areas` on a custom shape, as the formulas of the cells that place words in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Area {
    /// Its width.
    pub width: String,
    /// Its left side, across the frame.
    pub left: String,
    /// Its middle, across the frame: the `TxtPinX`.
    pub middle: String,
    /// Its right side, across the frame.
    pub right: String,
    /// Its height.
    pub height: String,
    /// Its top, up the frame.
    pub top: String,
    /// Its middle, up the frame: the `TxtPinY`.
    pub upright_middle: String,
    /// Its bottom, up the frame.
    pub bottom: String,
}

impl Area {
    /// The bytes of the formulas.
    pub(crate) fn bytes(&self) -> usize {
        [&self.width, &self.left, &self.middle, &self.right, &self.height, &self.top, &self.upright_middle, &self.bottom]
            .into_iter()
            .map(String::len)
            .fold(0, usize::saturating_add)
    }
}
