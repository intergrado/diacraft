//! The shapes of the file that the save writes again as new ones: each goes, and the shape is written where it stood.

mod another_figure;
mod other_element;

use std::collections::HashSet;

use diacraft_doc::Page;

use super::args::ComparePage;
use super::classify_shape::WORDS_INTO_GROUP;
use super::file_shapes::FileShapes;
use super::{Node, Nodes};
use crate::index::PageShapes;
use crate::limits::Limits;
use crate::write::elements::{own, picture_words};
use crate::write::{WriteError, WriteWork};
use another_figure::draws_another_figure;
use other_element::needs_another;

/// The groups of the model's page that the file holds as groups and of whose members the model keeps none: their members were all made again (the Planting Key's, when it shows
/// other parts). Such a group is written as a new group where it stood and the file's goes, so no element of the file is moved or edited. A group that keeps one member of the file's is not
/// one: a member added to it is still refused.
pub(super) fn groups(doc: &Page, base: &Page, held: &PageShapes, limits: &Limits, work: &mut WriteWork) -> Result<HashSet<u32>, WriteError> {
    let mut out = HashSet::new();
    let mut groups: Option<HashSet<u32>> = None;
    for shape in doc.shapes.iter().filter(|s| !s.children.is_empty() && held.ordinal(s.id).is_some()) {
        let mut pending: Vec<&diacraft_doc::Shape> = shape.children.iter().map(|c| &**c).collect();
        let mut all_new = true;
        while let Some(member) = pending.pop() {
            work.charge_compared(limits)?;
            if held.ordinal(member.id).is_some() {
                all_new = false;
                break;
            }
            pending.extend(member.children.iter().map(|c| &**c));
        }
        if all_new && groups.get_or_insert_with(|| base.shapes.iter().filter(|s| !s.children.is_empty()).map(|s| s.id).collect()).contains(&shape.id)
        {
            out.insert(shape.id);
        }
    }
    Ok(out)
}

/// Puts in `replaced` the shapes of the file whose element cannot say what they are now: those that gained or lost a picture ([`pictures`]), the objects whose words changed ([`reworded_objects`]), the groups of the file that are none any more, and the shapes that
/// are a group now ([`made_a_group`]), the groups that lost their members and hold shapes again among them ([`PageShapes::was_a_group`]), and those that another element draws now ([`needs_another`], [`draws_another_figure`]). The
/// indexes of `ctx` say which elements are a `draw:g`, which are the plain shape that a group without its members draws, and what outline each has. The page is `height` inches high. → Whether there is one.
pub(super) fn shapes(
    (nodes, height): (&Nodes<'_>, f64),
    ctx: &ComparePage<'_, '_>,
    replaced: &mut HashSet<u32>,
    work: &mut WriteWork,
) -> Result<bool, WriteError> {
    let before = replaced.len();
    let (held, file) = (ctx.indexes.0, &ctx.in_file);
    let mut files = FileShapes::of_page(ctx.file);
    for now in &nodes.doc {
        let is_group = own::is_drawn_group(now.shape);
        if (held.is_group(now.id) && !is_group)
            || (is_group && (held.was_a_group(now.id) || made_a_group(nodes, now)?))
            || needs_another(nodes, now, (file, height), &mut work.cells_compared)
            || draws_another_figure((nodes, now), ctx, &mut files, work)?
        {
            replaced.insert(now.id);
        }
    }
    reworded_objects(nodes, replaced, &mut work.cells_compared);
    let regrouped = replaced.len() > before;
    Ok(pictures(nodes, replaced)? || regrouped)
}

/// Puts in `replaced` the frames of embedded objects and tables whose words changed: no element of such a frame holds words of the shape's own, so the frame is written again, with its object and the
/// files beside it, and its words ride in DiaCraft's data.
fn reworded_objects(nodes: &Nodes<'_>, replaced: &mut HashSet<u32>, steps: &mut u64) {
    for now in nodes.doc.iter().filter(|now| picture_words::is_object(now.shape)) {
        let Some(was) = nodes.by_ord.get(&now.ord).and_then(|at| nodes.base.get(*at)) else { continue };
        if picture_words::is_object(was.shape) && !own::words_same(was.shape, now.shape, steps) {
            replaced.insert(now.id);
        }
    }
}

/// Whether the group `now` is a plain shape of the file: a data graphic of items makes it a group of the shapes that draw them, and Convert to Group one that others are put in. No element of a plain
/// shape holds a shape, so the group is written where it stood. A shape of the file that went into it moves with its own element. **An object goes with its element and the files beside it**, which no
/// group is given, and the words that another program wrote in a picture would go unseen: both are refused.
fn made_a_group(nodes: &Nodes<'_>, now: &Node<'_>) -> Result<bool, WriteError> {
    let Some(was) = nodes.by_ord.get(&now.ord).and_then(|at| nodes.base.get(*at)) else { return Ok(false) };
    if own::is_drawn_group(was.shape) {
        return Ok(false);
    }
    if picture_words::is_object_frame(was.shape) {
        return Err(WriteError::Unsupported(WORDS_INTO_GROUP));
    }
    if picture_words::holds_others_words(was.shape) {
        return Err(WriteError::Unsupported(picture_words::WORDS_TAKEN_WITH_PICTURE));
    }
    Ok(true)
}

/// Puts in `replaced` the shapes whose picture the model took away, gave another or gave first: a picture is a frame round its image and a shape without one is an outline, so no edit of
/// the one element makes the other. What the shape keeps of its element's markup the new one is given, or the note says it has no place there. **The words another program wrote in the image** would go
/// with it and nobody would know, so such a change is refused. An object frame is none of them. → Whether there is one.
fn pictures(nodes: &Nodes<'_>, replaced: &mut HashSet<u32>) -> Result<bool, WriteError> {
    let before = replaced.len();
    for now in &nodes.doc {
        let Some(was) = nodes.by_ord.get(&now.ord).and_then(|at| nodes.base.get(*at)) else { continue };
        let shapes = [was.shape, now.shape];
        if shapes.iter().all(|shape| shape.foreign.is_none())
            || own::foreign_same(was.shape.foreign.as_deref(), now.shape.foreign.as_deref())
            || shapes.iter().any(|shape| !shape.children.is_empty() || picture_words::is_object_frame(shape))
        {
            continue;
        }
        if picture_words::holds_others_words(was.shape) {
            return Err(WriteError::Unsupported(picture_words::WORDS_TAKEN_WITH_PICTURE));
        }
        replaced.insert(now.id);
    }
    Ok(replaced.len() > before)
}
