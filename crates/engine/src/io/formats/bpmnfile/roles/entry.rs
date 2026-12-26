//! One resource of the drawing's list, as the file gives it.

use std::sync::Arc;

/// A resource that the list takes.
pub(super) struct Entry {
    pub(super) name: Arc<str>,
    pub(super) is_entity: bool,
    /// Its number in the drawing. A name that stood in a drawing's rows and in no numbered row of its list has none, and gets one with the next edit of the list.
    pub(super) number: Option<u32>,
}
