//! An event on the edge of an expanded sub-process: it is a member of the sub-process that names the edge too, and it stays on the edge while a person moves it along the outline.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::fit::{Cause, refit};
use super::membership::{Graph, arrive};
use super::page::Page;
use super::{frozen_words, lock_holds, locked_words};
use crate::draw::Problem;
use crate::draw::attached::{glue_reach, side_at};
use crate::solutions::process::graph::ElementKind;

/// Keeps the event `id`, which was moved and is in the containers `now`, on the edge of the expanded sub-process it was on, on the side it is at now. → whether it stays: not for another shape, nor for an
/// event whose middle is farther from the outline than an end of a connector is glued.
pub(super) fn stays(page: &Page<'_>, graph: &mut Graph, id: u32, now: &[u32]) -> Result<bool, Problem> {
    let Some(holder) = edge_holder(page, id, now)? else { return Ok(false) };
    let (Some(on), Some(b)) = (page.bounds(holder)?, page.bounds(id)?) else { return Ok(false) };
    let middle = b.centre();
    let inner = (middle.0 - on.x0, middle.1 - on.y0);
    let Some(side) = side_at((on.x1 - on.x0, on.y1 - on.y0), inner, glue_reach(page.doc, page.k)) else { return Ok(false) };
    graph.join(page, holder, id, Some(side.edge()))?;
    Ok(true)
}

/// Makes each of `events`, an event with its expanded sub-process and the edge (0 to 3) of it, a member on that edge and of no other container, as `container.attach_edge` leaves it. Nothing moves and
/// nothing is fitted: the places are a file's. The page is read once and written once.
pub(crate) fn join_edges(doc: &mut Document, page: u32, events: &[(u32, u32, usize)]) -> Result<(), Problem> {
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        for &(event, holder, edge) in events {
            if !p.has(event) || !p.has(holder) {
                continue;
            }
            for other in graph.containers_of(&p, event)?.into_iter().filter(|other| *other != holder) {
                graph.leave(&p, other, event)?;
            }
            graph.join(&p, holder, event, Some(edge))?;
        }
        graph
    };
    graph.write(doc, page).map(drop)
}

/// Takes the event `id` of page `page` off the edge of the expanded sub-process it is on: it is no member of it any more, and joins what stands round it, a lane say. The event stays where it is.
/// Refused where a lock keeps the members of the sub-process. → whether it was on an edge.
pub(crate) fn leave_edge(doc: &mut Document, page: u32, id: u32) -> Result<bool, Problem> {
    let before = doc.clone();
    let (graph, affected) = {
        let p = Page::read(doc, page)?;
        if !p.has(id) {
            return Ok(false);
        }
        let mut graph = Graph::new();
        let now = graph.containers_of(&p, id)?;
        let Some(holder) = edge_holder(&p, id, &now)? else { return Ok(false) };
        if lock_holds(&p, holder, id)? {
            return Err(locked_words(id, holder, "taken off its edge"));
        }
        if let Some(layer) = p.locked_layer(holder)? {
            return Err(frozen_words(id, holder, &layer, "taken off its edge"));
        }
        graph.come_off(&p, holder, id)?;
        let affected = arrive(&p, &mut graph, &[id], &HashSet::new())?;
        (graph, affected)
    };
    graph.write(doc, page)?;
    if !affected.is_empty() {
        refit(doc, page, &affected, Cause::Edit(&before))?;
    }
    Ok(true)
}

/// The expanded sub-process on whose edge the event `id` of page `page` is. `None` for a shape that is on none, and for a page the engine cannot read in the work one command may take.
pub(crate) fn edge_holder_of(doc: &Document, page: u32, id: u32) -> Option<u32> {
    let p = Page::read(doc, page).ok()?;
    if !p.has(id) {
        return None;
    }
    let now = Graph::new().containers_of(&p, id).ok()?;
    edge_holder(&p, id, &now).ok().flatten()
}

/// Whether the container `id` of page `page` has Lock Container on. `false` for a page the engine cannot read.
pub(crate) fn is_locked_holder(doc: &Document, page: u32, id: u32) -> bool {
    Page::read(doc, page).ok().is_some_and(|p| p.has(id) && p.candidate(id).is_ok_and(|candidate| candidate.locked))
}

/// The expanded sub-process among the containers `now` of the shape `id` on whose edge it is, when it is an event.
fn edge_holder(page: &Page<'_>, id: u32, now: &[u32]) -> Result<Option<u32>, Problem> {
    if now.is_empty() {
        return Ok(None);
    }
    let ties = page.ties(id)?;
    let Some(holder) = now.iter().copied().find(|holder| ties.ids_on_edge(*holder)) else { return Ok(None) };
    let kind = |id: u32| page.sheet(id).and_then(|sheet| ElementKind::of(&page.reader, &sheet));
    let is_event = matches!(kind(id), Some(ElementKind::Event { .. }));
    Ok((is_event && kind(holder).is_some_and(ElementKind::is_expanded)).then_some(holder))
}
