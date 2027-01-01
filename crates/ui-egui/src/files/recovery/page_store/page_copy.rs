//! The part of a drawing's recovery copy that is in the page's store.

use diacraft_engine::recovery::Version;

/// The part of a drawing's recovery copy that is in the page's store. It moves with its drawing.
#[derive(Default)]
pub(in crate::files::recovery) struct PageCopy {
    /// The id of the copy: of its first write, or of the copy the drawing was opened from, which the next write goes over.
    pub(in crate::files::recovery) id: Option<String>,
    /// The version of the last write that was asked for, whatever became of it: a page that is left writes a version once.
    pub(super) asked: Version,
    /// Whether it was said of this drawing that the browser has no room for its copy.
    pub(super) told_full: bool,
    /// Whether it was said that the drawing is too large for a copy.
    pub(super) told_large: bool,
}

impl PageCopy {
    /// The drawing has no copy any more. → the id of the one it had. What was said of the drawing stays said.
    pub(super) fn let_go(&mut self) -> Option<String> {
        self.asked = Version::default();
        self.id.take()
    }
}
