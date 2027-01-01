//! The two-ended shapes of the file that another element draws now: a line that became a figure, and an outline that the element in the file cannot hold any more.

use std::sync::Arc;

use super::super::classify_shape::{SIZE_OF_THE_FRAME, is_drawn_otherwise, is_outlined, is_reframed};
use super::super::document::in_file::InFile;
use super::super::{Home, Node, Nodes, ends_rounded, rounded};
use crate::ext::fingerprint::OutlineKind;
use crate::read::is_dimension_line;
use crate::write::elements::groups::FRAME_TOLERANCE;
use crate::write::elements::own;
use crate::write::elements::shapes::is_own_figure;
use crate::write::splice::shapes::poly::{self, Outline};
use crate::write::splice::shapes::route::Seg;

/// **Whether the two-ended shape `now` is drawn by another element now than the file has it as**, so that it is written anew where it stood, as the first save of such a shape writes it. `file` says what
/// outline each element has, and the page is `height` inches high.
///
/// * One that the file has as a `draw:polyline` or a `draw:path`, whose outline is another: when it needs the other of the two, or neither.
/// * One that the file has as an outline along a route ([`diacraft_doc::connector_block`]) and that changed at all.
/// * One that the file has as a `draw:line`: when an outline says its figure, and its frame or its rows are others between the same two ends, its rows draw a figure now where they drew the line, wherever its ends
///   are ([`is_drawn_otherwise`]), or it is in a group and was edited there. (DiaCraft 0.3.0 wrote each figure of a group as the line between its ends.)
pub(super) fn needs_another(nodes: &Nodes<'_>, now: &Node<'_>, (file, height): (&InFile<'_>, f64), steps: &mut u64) -> bool {
    let Some(was) = nodes.by_ord.get(&now.ord).and_then(|at| nodes.base.get(*at)) else { return false };
    let segments = own::is_segment(was.shape) && own::is_segment(now.shape);
    if !segments || (Arc::ptr_eq(&was.shape.sheet, &now.shape.sheet) && was.outer == now.outer) {
        return false;
    }
    let natives = file.natives(was.id);
    if !is_outlined(natives.as_ref()) {
        return is_line_outlined_now(was, now, height, steps);
    }
    // An outline along a route is glued in DiaCraft's data alone, and its rows change with every route: it is written anew.
    if diacraft_doc::connector_block::has_outline(&now.shape.sheet) {
        return true;
    }
    let outline = |node: &Node<'_>, steps: &mut u64| poly::outline_of(&node.shape.sheet, &node.outer, steps);
    let (old, new) = (outline(was, steps), outline(now, steps));
    let stays = match (&old, &new) {
        (Some(old), Some(new)) => is_one_outline(old, new),
        (old, new) => old.is_none() && new.is_none(),
    };
    if stays {
        return false;
    }
    let path = natives.and_then(|natives| natives.outline).is_some_and(|outline| outline.kind == OutlineKind::Path);
    new.and_then(|new| poly::placed(&new.segs, new.filled, height)).is_none_or(|placed| placed.path != path)
}

/// Whether the file's `draw:line` of `was` is a figure that an outline says now, and was edited: on the page, its rows drew the line and draw a figure, or its frame or its rows are others and its ends are where
/// they were (a line whose ends were dragged keeps its element); in a group, anything of it is another ([`is_edited`]). A connector, a dimension line and a picture are none.
fn is_line_outlined_now(was: &Node<'_>, now: &Node<'_>, height: f64, steps: &mut u64) -> bool {
    let (b, d) = (&was.shape.sheet, &now.shape.sheet);
    if b.cell("ShapeRouteStyle").is_some() || is_dimension_line(b) || was.shape.foreign.is_some() || now.shape.foreign.is_some() || !is_own_figure(d)
    {
        return false;
    }
    let of_the_page = was.home == Home::Page && now.home == Home::Page;
    let ends_stay = own::ends(b, &was.outer).zip(own::ends(d, &now.outer)).is_some_and(|(old, new)| ends_rounded(&old, &new, FRAME_TOLERANCE));
    let another = if of_the_page {
        (ends_stay && (is_resized(was, now) || !has_the_rows_of(was, now))) || is_drawn_otherwise(was, now, steps)
    } else {
        !ends_stay || is_edited(was, now, steps)
    };
    another && poly::outline_of(d, &now.outer, steps).and_then(|new| poly::placed(&new.segs, new.filled, height)).is_some()
}

/// Whether anything of the line but its ends is another than in the file: how the page has it, its cells and sections, its words or its name. Where it stands in its group is none of it: another member may have moved the
/// corner that the group measures it from.
fn is_edited(was: &Node<'_>, now: &Node<'_>, steps: &mut u64) -> bool {
    is_reframed(was, now)
        || !own::sheet_same_but(&was.shape.sheet, &now.shape.sheet, &own::POSE_CELLS, steps)
        || !own::words_same(was.shape, now.shape, steps)
        || was.shape.name != now.shape.name
}

/// Whether the frame of the line is of another size, or its pin is elsewhere in it.
fn is_resized(was: &Node<'_>, now: &Node<'_>) -> bool {
    let number = |node: &Node<'_>, name: &str| own::cell_number(&node.shape.sheet, name);
    SIZE_OF_THE_FRAME.iter().any(|name| number(was, name).zip(number(now, name)).is_some_and(|(old, new)| !rounded(old, new)))
}

/// Whether the two shapes hold the same `Geometry` sections.
fn has_the_rows_of(was: &Node<'_>, now: &Node<'_>) -> bool {
    let rows = |node: &Node<'_>| node.shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect::<Vec<_>>();
    rows(was) == rows(now)
}

/// Whether two outlines draw the same way through the same points.
fn is_one_outline(a: &Outline, b: &Outline) -> bool {
    let near = |p: (f64, f64), q: (f64, f64)| rounded(p.0, q.0) && rounded(p.1, q.1);
    let one = |(a, b): (&Seg, &Seg)| match (*a, *b) {
        (Seg::Move(p), Seg::Move(q)) | (Seg::Line(p), Seg::Line(q)) => near(p, q),
        (Seg::Curve(c1, c2, p), Seg::Curve(d1, d2, q)) => near(c1, d1) && near(c2, d2) && near(p, q),
        _ => false,
    };
    a.filled == b.filled && a.segs.len() == b.segs.len() && a.segs.iter().zip(&b.segs).all(one)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/changes/compare/replaced/other_element/tests.rs"]
mod tests;
