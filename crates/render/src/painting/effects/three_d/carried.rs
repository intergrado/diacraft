//! The fill's outline and the line's path of a shape, carried by the projection of its front face, in the frame the straight map of that face makes: drawn through that map, they are where the face is seen.

use kurbo::{Affine, BezPath};

use crate::cells::style::FillLook;

use super::{FrontArt, Homography};

/// The fill's outline and the line's path of a shape, carried by the projection of its front face, in the frame the straight map of that face
/// makes: drawn through that map, they are where the face is seen.
pub(super) struct Carried {
    pub(super) fill: BezPath,
    pub(super) stroke: BezPath,
}

impl Carried {
    /// `None` where one of them is not carried, as one of too many points is: both are then drawn by the straight map, so that they still meet. One that is not painted is left empty,
    /// and is no reason for that.
    pub(super) fn of(warp: &Homography, to_paper: Affine, to_face: Affine, art: &FrontArt<'_, '_>) -> Option<Carried> {
        let back = to_face.inverse();
        if !back.as_coeffs().iter().all(|c| c.is_finite()) {
            return None;
        }
        let carry = |local: &BezPath, painted: bool| {
            if painted { warp.warp(&(to_paper * local.clone())).map(|path| back * path) } else { Some(BezPath::new()) }
        };
        Some(Carried { fill: carry(art.fill_local, !matches!(art.fill, FillLook::None))?, stroke: carry(art.stroke_local, art.line.is_some())? })
    }
}
