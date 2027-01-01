//! What an Ungroup passes over and names in its answer, beside the groups with `LockGroup` (`docs/commands/shapes.md`): a callout of the Insert tab, which is one shape to a person also
//! where a design draws it with several, and a list and the parts of a cross-functional flowchart, whose members would be left with no holder and no order.

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeType};

use crate::draw::container::more_than_a_group;
use crate::draw::protect::{Passed, Why, name_of, split_ungroup};
use crate::draw::{Problem, callouts, page_index};

/// Whether the shape `id` of `page` is a callout of the gallery: one that DiaCraft made, or one of a style of the reference gallery that a drawing holds.
fn is_of_the_gallery(doc: &Document, page: u32, id: u32) -> bool {
    callouts::info(doc, page, id).is_ok_and(|info| info.style.is_some() || info.nearest.is_some())
}

/// The shapes `ids` that an Ungroup names: those that it may take apart, and those that it passes over. A lock that is on is told before what the shape is.
pub(crate) fn split_apart(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    let (free, mut passed) = split_ungroup(doc, page, ids)?;
    let kept = more_than_a_group(doc, page, &free)?;
    let mut seen: HashSet<u32> = HashSet::with_capacity(free.len());
    let mut left = Vec::with_capacity(free.len());
    for id in free {
        let why = if kept.contains(&id) { Some(Why::KeepsOrder) } else { is_of_the_gallery(doc, page, id).then_some(Why::Callout) };
        match (why, page_index::find_shape(doc, page, id)) {
            (Some(why), Some(at)) => {
                if seen.insert(id) {
                    passed.push(Passed { id, name: name_of(doc, &at, id), why });
                }
            }
            _ => left.push(id),
        }
    }
    Ok((left, passed))
}

/// Whether each group among the shapes `ids` of `page` is a callout of the gallery, for which the window keeps its Ungroup row gray.
pub fn only_callouts(doc: &Document, page: u32, ids: &[u32]) -> bool {
    ids.iter().all(|id| {
        let shape = page_index::find_shape(doc, page, *id).and_then(|at| doc.shape(&at));
        shape.is_none_or(|shape| shape.kind != ShapeType::Group && shape.children.is_empty()) || is_of_the_gallery(doc, page, *id)
    })
}
