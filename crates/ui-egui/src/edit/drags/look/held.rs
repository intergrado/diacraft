//! What is in a drag, read once for it.

use super::{GrayLine, Way};

/// What is in a drag, read once for it, and again when the drawing or the copy key changes.
pub(in crate::edit) struct Held {
    /// The drawing, its revision and the page.
    pub(super) of: (u64, u64, u32),
    /// The shapes that the release moves.
    pub(super) moving: Vec<u32>,
    /// Whether the release makes copies of them.
    pub(super) copy: bool,
    /// They and what goes along with them, by the way they go.
    pub(super) ways: Vec<Way>,
    /// The connectors whose route the drag changes.
    pub(super) lines: Vec<GrayLine>,
    /// Whether they are few enough for a picture.
    pub(super) has_a_copy: bool,
}
