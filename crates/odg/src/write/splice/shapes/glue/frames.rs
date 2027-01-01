//! The frames of a shape a `draw:glue-point` is written again for, and where the page's axes went as the shape moved from the one to the other.

use super::said::Way;
use crate::write::elements::geometry::GlueFrame;

/// The frames of a shape a `draw:glue-point` is written again for: the one it has now, and the one its element was written in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frames<'f> {
    pub now: &'f GlueFrame,
    pub was: Option<&'f GlueFrame>,
}

impl Frames<'_> {
    /// Where a direction of the page went with the shape.
    pub(super) fn carried(&self, way: Way) -> Option<Way> {
        Some(self.now.place.page_direction(self.was?.place.local_direction(way)))
    }

    /// [`Frames::carried`] for each axis of the page, when each went to an axis of the page: the shape was turned by whole quarter turns, flipped or not.
    pub(super) fn quarter(&self) -> Option<(Way, Way)> {
        let axis = |(x, y): Way| {
            let step = (x.round(), y.round());
            ((x - step.0).abs() < 1e-9 && (y - step.1).abs() < 1e-9).then_some(step)
        };
        Some((axis(self.carried((1.0, 0.0))?)?, axis(self.carried((0.0, 1.0))?)?))
    }
}
