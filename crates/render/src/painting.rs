//! How a frame is painted: the seam to what it draws on, the `vello_cpu` surface, the target that measures, clipping, fills, lines, effects and pictures.

pub(super) mod canvas;
pub(super) mod clip;
pub(super) mod effects;
pub(super) mod extent;
pub(crate) mod fill;
pub(crate) mod line;
pub(super) mod picture;
pub(super) mod target;
