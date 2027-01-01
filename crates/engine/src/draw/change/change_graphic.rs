//! The data graphic of a shape that is changed for another master: its members and the cells it wrote are no part of the swap, and it is drawn again on the shape
//! the swap made ([`redrawn`]).

use diacraft_doc::{Document, Shape};

use super::Done;
use crate::draw::Problem;
use crate::draw::data_graphic::{self, host::redrawn};

/// Why the shape cannot be changed for a master because of what it holds: shapes of the person's own, or the items of a data graphic the drawing has not, which could
/// not be drawn again. `None` for one that holds nothing but the shapes of its master and the items of a data graphic of the drawing's.
pub(super) fn refusal(doc: &Document, shape: &Shape) -> Option<String> {
    let id = shape.id;
    let mut items = false;
    for member in shape.children.iter().filter(|c| c.master_shape.is_none()) {
        if !data_graphic::is_member(doc, member) {
            return Some(format!(
                crate::said!("shape {id} is a group of shapes of your own, which a master would replace: change its members, or ungroup it first"),
                id = id
            ));
        }
        items = true;
    }
    (items && !redrawn::is_known(doc, shape)).then(|| {
        format!(crate::said!("shape {id} shows a data graphic that the drawing does not hold, which could not be drawn on another shape: take it off first (No Data Graphic)"), id = id)
    })
}

/// Whether the shape holds an item of a data graphic.
pub(super) fn shows_items(doc: &Document, shape: &Shape) -> bool {
    shape.children.iter().any(|c| data_graphic::is_member(doc, c))
}

/// Whether the shape holds a member that no data graphic drew.
pub(super) fn holds_its_own(doc: &Document, shape: &Shape) -> bool {
    shape.children.iter().any(|c| !data_graphic::is_member(doc, c))
}

/// Draws the data graphic of each changed shape again, once the shape has its frame, its data and the cells its master lists. New ids are above `above`. → the highest id given, 0 where no
/// changed shape has one.
pub(super) fn drawn_again(doc: &mut Document, page: u32, done: &[Done], above: u32) -> Result<u32, Problem> {
    let hosts: Vec<u32> = done.iter().filter(|d| doc.shape(&d.at).is_some_and(|shape| data_graphic::has_graphic(doc, shape))).map(|d| d.id).collect();
    if hosts.is_empty() { Ok(0) } else { redrawn::draw_again(doc, page, &hosts, &redrawn::Had::new(), above) }
}
