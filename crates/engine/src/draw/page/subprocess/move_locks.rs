//! What a lock keeps Create from Selection from doing: asked before anything moves, and refused in the words of the lock, which name the shape.

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeRef};

use super::move_plan::MovePlan;
use crate::draw::{Problem, Which, container, layers, protect};

/// What the words say is not done to the shapes.
const MOVED: &str = "moved";

/// Refuses, in words, when a lock keeps a shape of `goes`, which is all that would leave page `page`, or an end that would be glued again: Protection's locks against deletion and on a
/// connector's end, a locked layer, and Lock Container of a container that stays.
pub(super) fn refuse_locked(doc: &Document, page: u32, plan: &MovePlan, goes: &[(u32, ShapeRef)]) -> Result<(), Problem> {
    let taken = protect::deletable_for(doc, page, &plan.named, MOVED)?;
    if !taken.passed.is_empty() {
        return Err(protect::refusal(&taken.passed, MOVED));
    }
    layers::refuse_locked(doc, page, &plan.named)?;
    let named: HashSet<u32> = plan.named.iter().copied().collect();
    let followers = goes.iter().filter(|(id, _)| !named.contains(id)).filter_map(|(id, at)| Some((*id, at.clone(), &**doc.shape(at)?)));
    layers::refuse_locked_followers(doc, page, followers, MOVED)?;
    let tops: Vec<u32> = goes.iter().map(|(id, _)| *id).collect();
    layers::refuse_locked_in_group(doc, page, &tops, MOVED)?;
    container::check_delete(doc, page, &taken, &[], MOVED)?;
    let glued: Vec<u32> = plan.crossings.iter().map(|crossing| crossing.line).collect();
    layers::refuse_locked(doc, page, &glued)?;
    for crossing in &plan.crossings {
        if let Some(refusal) = protect::end_refusal(doc, page, crossing.line, crossing.which == Which::Begin)? {
            return Err(refusal);
        }
    }
    Ok(())
}
