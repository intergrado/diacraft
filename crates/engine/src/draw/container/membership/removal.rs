//! **Remove from Container** (`container.remove_member`, `docs/commands/containers.md`): each shape leaves the container that is named as its own. A shape in a lane leaves the list of lanes and
//! the phase with it, in one step, so that no shape is left in a phase without its lane. A container that a lock holds loses no member.

use diacraft_doc::Document;

use super::named::named_holder;
use super::{Graph, flow_ties, lane_ties};
use crate::draw::Problem;
use crate::draw::container::fit::{Cause, Fitted, refit};
use crate::draw::container::lists::{self, Role};
use crate::draw::container::page::{Page, Unique};
use crate::draw::container::{frozen_words, items, lock_holds, locked_words};

/// A shape that left a container.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Removed {
    pub shape: u32,
    pub container: u32,
}

/// Takes each of `ids` out of its container ([`taken`]) and fits the containers that lost a shape. → what left, and the fit. Refused in words when a lock holds a shape in one of its containers,
/// and when no shape would leave.
pub(crate) fn remove_member(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(Vec<Removed>, Fitted), Problem> {
    let before = doc.clone();
    let mut removed = Vec::new();
    let mut to_fit = Unique::new();
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        for id in ids {
            for holder in taken(&p, &mut graph, *id)? {
                if lock_holds(&p, holder, *id)? {
                    return Err(locked_words(*id, holder, "removed from it"));
                }
                if let Some(layer) = p.locked_layer(holder)? {
                    return Err(frozen_words(*id, holder, &layer, "removed from it"));
                }
                graph.leave(&p, holder, *id)?;
                removed.push(Removed { shape: *id, container: holder });
                if !lane_ties::names_only(&p, holder)? {
                    to_fit.push(holder);
                }
            }
        }
        if removed.is_empty() {
            return Err(nothing_leaves(&p, &mut graph, ids)?);
        }
        graph
    };
    graph.write(doc, page)?;
    // The items of a classifier that left a container go with it.
    let mut shapes = Unique::new();
    for r in &removed {
        shapes.push(r.shape);
    }
    items::sync_items(doc, page, &shapes.into_vec())?;
    let to_fit = to_fit.into_vec();
    let fitted = if to_fit.is_empty() { Fitted::default() } else { refit(doc, page, &to_fit, Cause::Edit(&before))? };
    Ok((removed, fitted))
}

/// The containers Remove from Container takes the shape `id` out of: the one named for it, and with a lane the list of lanes and the phase beside it; every one it has when none is named. None for
/// a shape in no container, a part of a swimlane structure, and a connector glued to two shapes, which is in what holds both.
pub(super) fn taken(page: &Page<'_>, graph: &mut Graph, id: u32) -> Result<Vec<u32>, Problem> {
    if !page.has(id)
        || matches!(lists::role(page, id)?, Role::Lane | Role::Lanes | Role::Phases | Role::Phase)
        || flow_ties::both_shapes(page, graph, id)?.is_some()
    {
        return Ok(Vec::new());
    }
    let holders = graph.containers_of(page, id)?;
    let Some(named) = named_holder(page, &holders)? else { return Ok(holders) };
    if page.candidate(named)?.role != Role::Lane {
        return Ok(vec![named]);
    }
    let mut out = Vec::with_capacity(holders.len());
    for holder in holders {
        if holder == named || lane_ties::names_only(page, holder)? {
            out.push(holder);
        }
    }
    Ok(out)
}

/// Why no shape of `ids` leaves a container, as the command's error says it.
fn nothing_leaves(page: &Page<'_>, graph: &mut Graph, ids: &[u32]) -> Result<Problem, Problem> {
    let [id] = ids else { return Ok(Problem::failed("none of the shapes is in a container that it can leave")) };
    let glued = page.has(*id) && flow_ties::both_shapes(page, graph, *id)?.is_some() && !graph.containers_of(page, *id)?.is_empty();
    Ok(Problem::failed(if glued {
        format!("shape {id} is a connector glued to two shapes: it is in the containers that hold both")
    } else {
        format!("shape {id} is in no container")
    }))
}
