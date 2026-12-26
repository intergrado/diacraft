//! A box on the page about a shape's pin: its sides' distances from the pin in the page's axes (y up), each as a sum of the shape's size.

use crate::read::elements::connectors::Linear;

/// A box on the page about a shape's pin: its sides' distances from the pin in the page's axes (y up), each as a sum of the shape's size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Extent {
    pub left: Linear,
    pub right: Linear,
    pub bottom: Linear,
    pub top: Linear,
}

impl Extent {
    /// The frame of a shape square on the page: `Width` and `Height` about the pin.
    const FRAME: Extent = Extent {
        left: Linear { w: -0.5, h: 0.0, c: 0.0 },
        right: Linear { w: 0.5, h: 0.0, c: 0.0 },
        bottom: Linear { w: 0.0, h: -0.5, c: 0.0 },
        top: Linear { w: 0.0, h: 0.5, c: 0.0 },
    };

    /// Whether the box is the frame's, within what twelve places keep.
    pub(super) fn is_frame(&self) -> bool {
        self.is_near(&Extent::FRAME, 1e-12)
    }

    /// Whether each side is the same sum of the shape's size as the other box's, each factor to `within`: the two boxes then stretch alike with the shape.
    pub(super) fn is_near(&self, other: &Extent, within: f64) -> bool {
        let near = |a: Linear, b: Linear| (a.w - b.w).abs() < within && (a.h - b.h).abs() < within && (a.c - b.c).abs() < within;
        near(self.left, other.left) && near(self.right, other.right) && near(self.bottom, other.bottom) && near(self.top, other.top)
    }

    pub(super) fn mid_x(&self) -> Linear {
        self.left.plus(self.right).times(0.5)
    }

    pub(super) fn mid_y(&self) -> Linear {
        self.bottom.plus(self.top).times(0.5)
    }
}
