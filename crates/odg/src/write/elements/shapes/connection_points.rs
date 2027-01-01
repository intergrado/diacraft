//! The connection points of a new shape: what a caller gives a group, and the elements a line, a picture and a group write.

pub(in crate::write) mod file_points;
pub(super) mod group_point;
pub(in crate::write) mod group_points;
pub(super) mod line_glue;
pub(super) mod line_outline;
pub(super) mod model_points;
pub(super) mod picture_glue;
pub(super) mod standard_rows;
