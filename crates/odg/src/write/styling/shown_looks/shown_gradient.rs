//! The gradient the fill of a shape is, worked out to numbers.

/// The gradient the fill of a shape is, worked out to numbers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownGradient {
    /// The layout as `FillGradientDir` says it, 0 to 13.
    pub dir: u8,
    /// The angle of a linear one in radians, as `FillGradientAngle` says it.
    pub angle: f64,
    /// The colour of each stop as `0xRRGGBB` and its place from 0 to 1, in the order of the places. Ten at the most count.
    pub stops: Vec<(u32, f64)>,
    /// The transparency that every stop has, from 0 to 1: `None` where the stops differ.
    pub see_through: Option<f64>,
    /// The boxes of the filled outline, for a linear gradient of a shape that stands between the quarter turns; `None` elsewhere, and where the outline cannot be told.
    pub outline: Option<OutlineBoxes>,
}

/// The boxes of the filled outline of a shape, in drawing units: a gradient that turns with its shape is laid out by the first in DiaCraft, and by the second in another program.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OutlineBoxes {
    /// The width and the height of the box of the outline in the shape's own frame.
    pub own: (f64, f64),
    /// The width and the height of the upright box round the outline as it stands on the page.
    pub upright: (f64, f64),
    /// The way from the middle of the upright box to the middle of the own box as it stands on the page, x to the right and y up.
    pub shift: (f64, f64),
}
