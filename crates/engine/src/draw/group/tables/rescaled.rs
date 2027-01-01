//! **The tables of a page whose drawing scale an edit changed**: a size in the drawing is another size on paper then, which is what opening lays a table out by. Each such table is laid out as one that has
//! a new size.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Page, ShapeList, TableMark};

use super::{Changed, page_before};

/// The tables of the pages of `next` whose drawing scale is not what it was in `before`.
pub(crate) fn rescaled(next: &Document, before: &Document) -> Vec<Changed> {
    let mut out = Vec::new();
    for (at, page) in next.pages.iter().enumerate() {
        let was = page_before(before, at, page);
        if was.is_some_and(|was| !Arc::ptr_eq(was, page) && scaled_other(next, before, was, page)) {
            tables_in(&page.shapes, page.id, 0, &mut out);
        }
    }
    out
}

/// Whether the drawing scale of `page` is not that of `was`. The two cells of the scale are looked at first: most edits leave them.
fn scaled_other(next: &Document, before: &Document, was: &Page, page: &Page) -> bool {
    let cells = ["PageScale", "DrawingScale"];
    cells.iter().any(|name| was.sheet.cell(name) != page.sheet.cell(name))
        && (crate::draw::units_per_inch(next, page.id) - crate::draw::units_per_inch(before, page.id)).abs() > f64::EPSILON
}

fn tables_in(shapes: &ShapeList, page: u32, depth: usize, out: &mut Vec<Changed>) {
    for shape in shapes.iter() {
        if shape.ext.get().is_some_and(|data| TableMark::of(&data.odf).is_some()) {
            out.push(Changed { page, table: shape.id, words: HashSet::new(), resized: true });
        } else if depth < MAX_SHAPE_DEPTH {
            tables_in(&shape.children, page, depth.saturating_add(1), out);
        }
    }
}
