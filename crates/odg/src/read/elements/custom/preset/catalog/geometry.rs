//! The geometry of a preset shape: its sub-paths.

use super::super::BezPath;

/// How a sub-path is filled. `Lighten`/`Darken` variants shade the shape's fill (3-D looking faces).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FillMode {
    Norm,
    None,
    Lighten,
    LightenLess,
    Darken,
    DarkenLess,
}

#[derive(Clone, Debug)]
pub(crate) struct SubPath {
    pub path: BezPath,
    pub fill: FillMode,
    pub stroke: bool,
}

#[derive(Clone, Debug)]
pub struct Geometry {
    pub paths: Vec<SubPath>,
}

impl FillMode {
    /// The shade of the mode, in per cent: none for a path in the shape's own fill, and for one that is not filled.
    pub(crate) fn shade(self) -> Option<i8> {
        match self {
            FillMode::Norm | FillMode::None => None,
            FillMode::Lighten => Some(40),
            FillMode::LightenLess => Some(20),
            FillMode::Darken => Some(-40),
            FillMode::DarkenLess => Some(-20),
        }
    }
}
