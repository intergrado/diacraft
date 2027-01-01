//! Where an end was let go near a shape, as [`EndBoxes`](super::EndBoxes) is asked of it.

use crate::draw::route::P;

/// Where an end was let go near a shape, in paper inches on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LetGo {
    /// The place that the pull of the shape brought the end to: a vertex, a handle of its box or a place on its outline.
    pub pulled: P,
    /// Where the pointer was.
    pub pointer: P,
    /// How many inches a pixel of the screen is.
    pub pixel: f64,
    /// How far an outline pulls, in screen pixels: the strength of Geometry.
    pub strength: u16,
}
