//! One shape that takes part in the check of overlapping shapes: the outlines the page shows of it, in the page's coordinates, and the one area they cover.

use std::cell::OnceCell;

use kurbo::{BezPath, Rect, Shape as _};

use crate::draw::shapeops;

/// One shape that takes part: its `ID`, the outlines it shows and the box that holds them.
pub(super) struct Item {
    pub(super) id: u32,
    fills: Vec<BezPath>,
    pub(super) bounds: Rect,
    /// The outlines as one area, for a shape of more than one outline: made when another shape's box first meets this one's, and kept.
    united: OnceCell<Option<BezPath>>,
}

impl Item {
    /// The shape that shows the outlines `fills`, each filled by the odd-crossings rule; `None` when it shows none, or their box is not a number.
    pub(super) fn of(id: u32, fills: Vec<BezPath>) -> Option<Item> {
        let bounds = fills.iter().map(|fill| fill.bounding_box()).reduce(|a, b| a.union(b))?;
        let is_a_number = [bounds.x0, bounds.y0, bounds.x1, bounds.y1].iter().all(|v| v.is_finite());
        is_a_number.then(|| Item { id, fills, bounds, united: OnceCell::new() })
    }

    /// The area the shape shows; `None` for outlines that the path library refuses to unite.
    pub(super) fn area(&self) -> Option<&BezPath> {
        if let [one] = self.fills.as_slice() {
            return Some(one);
        }
        self.united.get_or_init(|| shapeops::united(&self.fills)).as_ref()
    }
}
