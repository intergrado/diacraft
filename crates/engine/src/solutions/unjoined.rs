//! The parts that no connector joins, by the word their `User.DiaCraftPart` row holds: a Raised Bed, and the pipes
//! and fittings of a drain, which join one another end to end. AutoConnect takes none of them.

use diacraft_doc::{Document, ShapeRef, ShapeType};

use super::garden::{self, BED_MASTER, BED_PART};
use super::plumbing::{FITTING_PART, PIPE_PART, STENCIL};
use super::process::graph::is_element;
use crate::draw::{Reader, require_shape_indexed};

/// What a refusal calls a bed.
const BED_NAME: &str = "a Raised Bed";

/// The word of each part, and what a refusal calls it.
static PARTS: [(&str, &str); 3] = [(BED_PART, BED_NAME), (PIPE_PART, "a drain pipe"), (FITTING_PART, "a pipe fitting")];

/// Whether AutoConnect joins the shape `id` of `page` to nothing: its own `User.DiaCraftPart` or its master's names one of
/// these parts. A page or shape that is not there is none.
pub fn is_unjoined(doc: &Document, page: u32, id: u32) -> bool {
    require_shape_indexed(doc, page, id).is_ok_and(|at| unjoined_at(&Reader::new(doc), &at).is_some())
}

/// Whether the shape `id` of `page` has no AutoConnect arrows: no connector joins it, or it takes glue at its connection points only and an arrow glues to
/// the whole of its shape, or it is a group and no element of BPMN, whose figures are groups and have the arrows of any shape.
pub fn has_no_arrows(doc: &Document, page: u32, id: u32) -> bool {
    is_unjoined(doc, page, id) || crate::draw::takes_points_only(doc, page, id) || is_plain_group(doc, page, id)
}

/// Whether the shape `id` of `page` is a group and no element of BPMN. A page or shape that is not there is none.
fn is_plain_group(doc: &Document, page: u32, id: u32) -> bool {
    require_shape_indexed(doc, page, id)
        .is_ok_and(|at| doc.shape(&at).is_some_and(|shape| shape.kind == ShapeType::Group) && !is_element(&Reader::new(doc), &at))
}

/// Whether AutoConnect joins no drop of the built-in master `id`: it makes such a part, or a shape that takes glue at its connection points only.
pub fn is_unjoined_master(id: &str) -> bool {
    id == BED_MASTER
        || id.split_once('.').is_some_and(|(stencil, _)| stencil == STENCIL)
        || crate::stencil::find_master(id).is_some_and(crate::stencil::MasterSpec::takes_points_only)
}

/// Whether the shape `id` of `page` takes no glue at all: a Raised Bed. A page or shape that is not there is none.
pub fn is_unglued(doc: &Document, page: u32, id: u32) -> bool {
    require_shape_indexed(doc, page, id).is_ok_and(|at| unglued_at(&Reader::new(doc), &at).is_some())
}

/// What a refusal calls the shape at `at`, where no connector joins it.
pub(crate) fn unjoined_at(reader: &Reader<'_>, at: &ShapeRef) -> Option<&'static str> {
    let word = garden::part_word(reader, at)?;
    PARTS.iter().find(|(part, _)| *part == word.trim()).map(|(_, name)| *name)
}

/// What a refusal calls the shape at `at`, where it takes no glue at all, to its whole or to a point: a Raised Bed. The parts of a drain take
/// glue at their points, since a pipe's ends are glued to fittings.
pub(crate) fn unglued_at(reader: &Reader<'_>, at: &ShapeRef) -> Option<&'static str> {
    unjoined_at(reader, at).filter(|name| *name == BED_NAME)
}
