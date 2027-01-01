//! The colours that the word `swimlane` names (S-R17): those of the lane a cell stands in.

use super::{Colour, Key};

/// The fill, the line and the end of the gradient of a lane, as the lane resolved them: `None` is no colour. They are handed down to the cells in the lane, so that no chain of parents is
/// walked for a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LaneColours {
    /// `fillColor`.
    pub fill: Option<Colour>,
    /// `strokeColor`.
    pub stroke: Option<Colour>,
    /// `gradientColor`.
    pub gradient: Option<Colour>,
}

impl LaneColours {
    /// The lane's colour for `key`: `None` for no colour, and for any key but its three.
    pub fn of(&self, key: Key) -> Option<Colour> {
        match key {
            Key::FillColor => self.fill,
            Key::StrokeColor => self.stroke,
            Key::GradientColor => self.gradient,
            _ => None,
        }
    }
}
