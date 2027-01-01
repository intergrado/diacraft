//! An end that was placed on another connector before the connector's own ends are.

use super::End;
use crate::read::geom::Rect;

/// An end placed on another connector, and what the connector's route takes that other one to be: a shape with the box of its points (S-R65 point 6).
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct Given {
    pub(in crate::model) end: End,
    /// The box of the other connector's points, on the page.
    pub(in crate::model) around: Rect,
    /// No keys fix it: the route takes it to float on that box.
    pub(in crate::model) floats: bool,
}
