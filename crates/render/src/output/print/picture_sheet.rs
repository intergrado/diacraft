//! A sheet as large as one part of a page: a picture of the page, with no margins, header or footer.

use std::sync::Arc;

use kurbo::{Affine, Rect};

use crate::PageId;

use super::Sheet;

impl Sheet {
    /// A sheet as large as `area` of `page` (page paper inches, the origin at the page's lower left corner and y up), with no margins, header or
    /// footer: the top left corner of `area` is the sheet's. Only the part in `area` is drawn. `shapes` is as [`Sheet::shapes`]: `None` draws every
    /// shape and the background pages.
    ///
    /// The numbers are the caller's to check: an empty `area`, or one of numbers that are not numbers, makes a sheet nothing can be drawn on.
    pub fn picture(page: PageId, area: Rect, shapes: Option<Arc<[u32]>>) -> Sheet {
        let area = area.abs();
        let (width, height) = (area.width(), area.height());
        Sheet {
            page,
            number: 0,
            index: 0,
            col: 0,
            row: 0,
            width,
            height,
            printable: Rect::new(0.0, 0.0, width, height),
            to_sheet: Affine::new([1.0, 0.0, 0.0, -1.0, -area.x0, area.y1]),
            area: Some(area),
            shapes,
            labels: None,
        }
    }
}
