//! The shapes of the file that draw a figure now which their element has no room for: a line that a second segment took the two ends of, a figure that is a line with two ends again, and a polyline or a path of
//! two points that has more of them now, or a curve between them.

use std::sync::Arc;

use diacraft_doc::{Shape, Sheet};

use super::super::args::ComparePage;
use super::super::classify_shape::is_outlined;
use super::super::file_shapes::FileShapes;
use super::super::group_element::is_held_as_line;
use super::super::{Node, Nodes};
use crate::write::elements::geometry::shown::no_point;
use crate::write::elements::geometry::{PageWindow, written_outline};
use crate::write::elements::own;
use crate::write::elements::shapes::AsRead;
use crate::write::{WriteError, WriteWork};

/// **Whether the shape `now` draws a figure that its element in the file cannot hold**, so that it is written anew where it stood, as the first save of such a shape writes it:
///
/// * A line, or a figure along one, that has no two ends any more: a point was added to it, it was drawn on from an end or closed, or it is a box now.
/// * A figure that is a line with two ends: what an undo gives after a save of the figure.
/// * A polyline or a path of two points, which is a line too: any figure that is made of it.
///
/// **A figure that no path says is none of these**: what would stand in its place is a rectangle, and the save is refused in words. A connector and a dimension line keep their elements, and so do a group and a
/// picture, which are looked at elsewhere. A polygon, and a polyline or a path of more points, keep theirs too: their points or their path say what they can of an edit.
pub(super) fn draws_another_figure<'d>(
    (nodes, now): (&Nodes<'_>, &Node<'_>),
    ctx: &ComparePage<'_, 'd>,
    files: &mut FileShapes<'d>,
    work: &mut WriteWork,
) -> Result<bool, WriteError> {
    let Some(was) = nodes.by_ord.get(&now.ord).and_then(|at| nodes.base.get(*at)) else { return Ok(false) };
    let none_of_these = |shape: &Shape| own::is_drawn_group(shape) || shape.foreign.is_some();
    if Arc::ptr_eq(&was.shape.sheet, &now.shape.sheet) || none_of_these(was.shape) || none_of_these(now.shape) {
        return Ok(false);
    }
    let natives = ctx.in_file.natives(was.id);
    let gives_way = match (own::is_segment(was.shape), own::is_segment(now.shape)) {
        (true, true) => false,
        (true, false) => is_outlined(natives.as_ref()) || is_held_as_line(was.shape, natives.as_ref()),
        // (Two ends need no path: they are a line's at least.)
        (false, true) => return Ok(natives.is_some_and(|natives| natives.outline.is_some())),
        (false, false) => {
            is_one_way(&was.shape.sheet) && !is_one_way(&now.shape.sheet) && !no_point(&now.shape.sheet) && {
                let read = files.of((was, now), ctx.in_file.page(), work)?.unwrap_or(was.shape);
                is_of_points(read)
            }
        }
    };
    Ok(gives_way && has_a_path(now, ctx, &mut work.cells_compared))
}

/// Whether the outline of `sheet` is the straight way from one point to another.
fn is_one_way(sheet: &Sheet) -> bool {
    let mut outlines = sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && !section.del);
    let (Some(section), None) = (outlines.next(), outlines.next()) else { return false };
    let mut kinds = section.rows.iter().filter(|row| !row.del).map(|row| row.row_type.as_deref().unwrap_or_default());
    matches!((kinds.next(), kinds.next(), kinds.next()), (Some("MoveTo" | "RelMoveTo"), Some("LineTo" | "RelLineTo"), None))
}

/// Whether `read` was made of an element that says a way over points, a polyline or a path.
fn is_of_points(read: &Shape) -> bool {
    AsRead::of(read).is_ok_and(|read| matches!(read.element.as_str(), "polyline" | "path"))
}

/// Whether a path says the outline of the shape, so that a new element of it draws what the shape does.
fn has_a_path(node: &Node<'_>, ctx: &ComparePage<'_, '_>, steps: &mut u64) -> bool {
    let sheet = &node.shape.sheet;
    let rows = sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| section.rows.len() as u64);
    *steps = steps.saturating_add(rows.fold(0, u64::saturating_add));
    let side = |name: &str| own::cell_number(&ctx.doc.sheet, name).unwrap_or(0.0);
    written_outline(sheet, PageWindow::of(sheet, &node.outer, (side("PageWidth"), side("PageHeight")))).is_ok()
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/changes/compare/replaced/another_figure/tests.rs"]
mod tests;
