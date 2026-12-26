//! What Lock Container of a container holds, and the parts of a flowchart that it holds none of.

use std::collections::HashSet;

use super::lists;
use super::page::Page;
use crate::draw::Problem;

/// Whether Lock Container of the container `container` holds the shape `id`, which it holds or which leaves it: it is on, and `id` is none of a flowchart's own shapes where
/// `container` is a flowchart's frame. **A cross-functional frame's lock is inert for its flowchart's shapes** (the frame holds it on as the reference's
/// master does, and the reference deletes the lanes and lists under it), **and so is the lock of a list of phases for its phases**. Every
/// rule that asks a holder's lock about a shape asks here.
pub(super) fn lock_holds(page: &Page<'_>, container: u32, id: u32) -> Result<bool, Problem> {
    if !page.candidate(container)?.locked || (is_flowchart_frame(page, container)? && of_a_flowchart(page, id)?) {
        return Ok(false);
    }
    Ok(!(is_list_of_phases(page, container)? && page.is_phase(id)?))
}

/// Whether the shape is the list of phases of a flowchart or a pool, which holds Lock Container on as the reference's does on a page.
pub(super) fn is_list_of_phases(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    Ok(lists::role(page, id)? == lists::Role::Phases)
}

/// Whether the container `container` takes no new member `id`: Lock Container is on. A part of a flowchart, a list, a lane or a phase, still joins a flowchart's frame; what a
/// lane holds does not.
pub(super) fn lock_shuts_out(page: &Page<'_>, container: u32, id: u32) -> Result<bool, Problem> {
    Ok(page.candidate(container)?.locked && !(is_flowchart_frame(page, container)? && is_flowchart_part(page, id)?))
}

/// Whether the shape is the frame of a Cross-Functional Flowchart by its role: a frame, and not a BPMN pool's. A frame whose lists have gone is one still.
pub(super) fn is_flowchart_frame(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    Ok(lists::role(page, id)? == lists::Role::Frame && !is_pool_frame(page, id)?)
}

/// Whether the frame is a BPMN pool's: a pool that DiaCraft made says so in its own row, and one from a file by the category `Pool` (M12).
pub(super) fn is_pool_frame(page: &Page<'_>, frame: u32) -> Result<bool, Problem> {
    Ok(lists::is_pool(page, frame)? || page.categories(frame, "msvShapeCategories")?.iter().any(|word| word.eq_ignore_ascii_case("Pool")))
}

/// Whether the shape is a part of a flowchart: a list of lanes or of phases, a lane or a phase.
pub(super) fn is_flowchart_part(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    Ok(matches!(lists::role(page, id)?, lists::Role::Lanes | lists::Role::Phases | lists::Role::Lane | lists::Role::Phase))
}

/// Whether the shape is one of a flowchart's own: a part ([`is_flowchart_part`]), or a shape that a part holds at any depth, such as a shape dropped in a lane or what a
/// container in a lane holds. Each holder is looked at once.
fn of_a_flowchart(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    let mut seen = HashSet::from([id]);
    let mut left = vec![id];
    while let Some(shape) = left.pop() {
        if is_flowchart_part(page, shape)? {
            return Ok(true);
        }
        for holder in page.containers_of(shape)?.into_iter().chain(page.list_of(shape)?) {
            if seen.insert(holder) {
                left.push(holder);
            }
        }
    }
    Ok(false)
}

/// The refusal of a command that would take the member `member` out of the locked container `container`, so that it is `what`.
pub(super) fn locked_words(member: u32, container: u32, what: &str) -> Problem {
    Problem::failed(format!(
        // i18n: what = disbanded | grouped | ungrouped | moved to another container | put in another container | moved out of it | moved to another list | removed from it | taken off its edge | added to a group | added to the group | removed from the group | reordered | deleted
        "shape {member} is a member of the locked container {container}, so it cannot be {what}: unlock the container first"
    ))
}

/// The refusal of a command that would take the member `member` out of the container `container`, which is on the locked layer `layer`, so that it is `what`.
pub(super) fn frozen_words(member: u32, container: u32, layer: &crate::draw::layers::Layer, what: &str) -> Problem {
    Problem::bad(format!(
        // i18n: what = disbanded | grouped | ungrouped | moved to another container | put in another container | moved out of it | moved to another list | removed from it | taken off its edge | added to a group | added to the group | removed from the group | reordered | deleted
        "container {container} is on layer {ix} (\"{name}\"), which is locked, and shape {member} is a member of it: a container on a locked layer takes and loses no member, so the \
         shape cannot be {what}; unlock the layer first",
        ix = layer.ix,
        name = crate::text::shown(&layer.name, 64)
    ))
}
