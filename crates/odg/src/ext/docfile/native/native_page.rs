//! A page as the markup of the file gives it.

use std::sync::Arc;

use diacraft_doc::Sheet;

/// A page as the file's native markup alone gives it: what the reader built before it put the document file over it.
#[derive(Clone, Debug, Default)]
pub(crate) struct NativePage {
    pub id: u32,
    pub name_u: Option<Arc<str>>,
    pub sheet: Arc<Sheet>,
    /// Whether the markup's own layout names the way its paper is held, and not the reader from its size.
    pub layout_way: bool,
}
