//! The size, margins and orientation that a page layout of an `.odg` gives.

use crate::read::styling::styles::PageLayout;

/// The size, margins and orientation a page layout gives, in inches (`1` portrait, `2` landscape).
#[derive(Clone, Debug)]
pub(crate) struct LayoutSize {
    pub width: f64,
    pub height: f64,
    /// Left, right, top and bottom.
    pub margins: [Option<f64>; 4],
    pub orientation: Option<u8>,
}

/// What the page layout `layout` gives, `None` when it names no width or height.
pub(super) fn layout_size(layout: &PageLayout) -> Option<LayoutSize> {
    Some(LayoutSize {
        width: layout.width.as_ref()?.inches,
        height: layout.height.as_ref()?.inches,
        margins: std::array::from_fn(|at| layout.margins.get(at).and_then(|m| m.as_ref()).map(|m| m.inches)),
        orientation: match layout.orientation.as_deref() {
            Some("portrait") => Some(1),
            Some("landscape") => Some(2),
            _ => None,
        },
    })
}
