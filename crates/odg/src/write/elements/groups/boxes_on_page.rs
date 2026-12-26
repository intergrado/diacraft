//! What each new group of a page takes up there for LibreOffice, which places the glue points of a group by it.

use std::collections::HashSet;

use diacraft_doc::Shape;

use super::super::hidden_text::hides_text;
use super::super::own;
use super::super::shapes::is_own_figure;
use super::{Box4, Span, extent_in, face_of, span_of};
use crate::read::Affine;
use crate::write::changes::compare::NewShape;
use crate::write::splice::shapes::poly;
use crate::write::{GroupFigures, HiddenText, WriteError};

/// The box on the page of each new group of `news`, the page `page`: what LibreOffice takes a group for when it places its glue points, the box of every shape inside it as each stands on the page **with the group's own face**
/// ([`face_of`], by the caller's `figures` and `hidden` texts), which is one more member. **A line is as large as the element it is written as**: the outline that it draws ([`outline_box`]), or its two ends, as for each of the shapes
/// `glued` at an end, which are connectors. (The frame of the group is measured by the ends of
/// every line, [`super::spans_inside`].) One pass from the last shape to the first, as [`super::spans_inside`]'s; the entry of a shape that is no group is its own box.
pub(crate) fn boxes_on_page(
    news: &[NewShape],
    (figures, hidden): (&GroupFigures, &HiddenText),
    (page, glued): (u32, &HashSet<u32>),
    steps: &mut u64,
) -> Result<Vec<Span>, WriteError> {
    let mut boxes: Vec<Span> = Vec::new();
    boxes.try_reserve_exact(news.len()).map_err(|_| WriteError::Limit { what: "memory for the new shapes of a page", max: news.len() as u64 })?;
    boxes.resize(news.len(), Span::Empty);
    let new_ids: HashSet<u32> = news.iter().map(|n| n.shape.id).collect();
    for (k, n) in news.iter().enumerate().rev() {
        *steps = steps.saturating_add(1);
        let framed = || extent_in(&n.shape, &n.outer).map_or(Span::Unreadable, Span::Box);
        let mut here = if own::is_drawn_group(&n.shape) {
            boxes.get(k).copied().unwrap_or(Span::Empty)
        } else {
            outline_box(&n.shape, &n.outer, glued, steps).map_or_else(framed, Span::Box)
        };
        if !n.shape.children.is_empty() {
            // A shape of the file that the group took in is no new shape: it counts from the model.
            let map = own::local_to_parent(&n.shape.sheet).map(|map| own::compose(&n.outer, &map));
            for member in n.shape.children.iter().filter(|m| !new_ids.contains(&m.id)) {
                let outline = map.as_ref().and_then(|map| outline_box(member, map, glued, steps));
                here = here.join(outline.map_or_else(|| span_of(member, steps).carried(map), Span::Box));
            }
            let figure = figures.get(&(page, n.shape.id)).map(|figure| &**figure);
            if face_of(&n.shape, figure, hides_text(&n.shape, hidden, Some(page))).is_some() {
                here = here.join(framed());
            }
        }
        for at in [Some(k), n.parent].into_iter().flatten() {
            if let Some(slot) = boxes.get_mut(at) {
                *slot = if at == k { here } else { slot.join(here) };
            }
        }
    }
    Ok(boxes)
}

/// The box on the page of the outline that a line of a geometry of its own is written as, `outer` the map of the groups round it: `None` for any other shape, for a line that is `glued` at an end, and for a
/// figure that no outline says.
fn outline_box(shape: &Shape, outer: &Affine, glued: &HashSet<u32>, steps: &mut u64) -> Option<Box4> {
    if own::is_drawn_group(shape) || !is_own_figure(&shape.sheet) || glued.contains(&shape.id) {
        return None;
    }
    let [left, bottom, right, top] = poly::extent(&poly::segs_of(&shape.sheet, outer, steps)?)?;
    (right > left && top > bottom).then_some((left, bottom, right, top))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/groups/boxes_on_page/tests.rs"]
mod tests;
