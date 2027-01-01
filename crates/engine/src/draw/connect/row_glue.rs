//! A row of a class, a Member or a Separator, stands for its class: an end that is let go on it is glued to the whole of the class that holds it.
//! The commands ask this of the shape a caller names. Glue that a drawing holds on a row already is not asked, and stays.

use diacraft_doc::{Document, SheetRef};

use super::connectors::End;
use crate::draw::container::classifier_lists_held;
use crate::draw::read::Reader;
use crate::draw::require_shape_indexed;
use crate::draw::routable::is_classifier_row;

/// The shape that an end let go on shape `id` of `page`, away from its connection points, is glued to: the class that holds it for a row of one, and the shape itself for any other, a row on
/// no class and a shape that is not there among them.
pub fn glue_shape(doc: &Document, page: u32, id: u32) -> u32 {
    let is_row = require_shape_indexed(doc, page, id).is_ok_and(|at| is_classifier_row(&Reader::new(doc), &SheetRef::Shape(at)));
    if !is_row {
        return id;
    }
    let held = classifier_lists_held(doc, page, &[id]).unwrap_or_default();
    held.first().and_then(|classes| classes.first().copied()).unwrap_or(id)
}

/// `end` with the shape it is glued to in place of the one it names ([`glue_shape`]): the whole of the class for a row of one, and the edge of the class for a place on the edge of a row. An end
/// at a connection point, on the path of a line or at a place is as it was.
pub(crate) fn glue_end(doc: &Document, page: u32, end: End) -> End {
    match end {
        End::Shape { id, point: None } => End::Shape { id: glue_shape(doc, page, id), point: None },
        End::Along { id, x, y } => End::Along { id: glue_shape(doc, page, id), x, y },
        End::Shape { .. } | End::Point { .. } => end,
    }
}
