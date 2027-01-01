//! What the drawing area paints over the picture while editing: the preview of a drag, connection points and glue, and the look of a selection with
//! its net and handles.

pub(super) mod diamond;
pub(crate) mod paint;
pub(super) mod select_look;
pub(super) mod select_many;

mod marks_behind;
mod snap_tip;
mod window_marks;
