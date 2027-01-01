//! Where the elements of a page stand: the pool, the lane and the sub-process that hold each, and the activity an event is attached to (to W10).

use std::collections::HashMap;

use diacraft_bpmn::model::Position;
use diacraft_doc::ShapeRef;

use super::ProcessGraph;
use super::element::Element;
use super::glue::Glue;
use super::holding::Holding;
use super::kind::ElementKind;
use super::pools::Pools;
use crate::draw::{Problem, Reader};

/// The way a flow runs at an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Incoming,
    Outgoing,
}

/// The shapes that hold one element, by their `ID`s.
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    frame: Option<u32>,
    lane: Option<u32>,
}

impl ProcessGraph {
    /// The activity that the event is glued to by its pin or its text handle, in [`ProcessGraph::elements`]. An event may stand on the edge of a sub-process too, which
    /// [`Element::attached_to`] takes first.
    pub(crate) fn glued_to(&self, element: usize) -> Option<usize> {
        self.glued.get(&element).copied()
    }

    /// The expanded sub-process on whose edge the element stands, in [`ProcessGraph::elements`].
    pub(crate) fn on_edge_of(&self, element: usize) -> Option<usize> {
        let to = self.elements.get(element)?.attached_to?;
        self.elements.get(to).filter(|of| of.kind.is_expanded()).map(|_| to)
    }

    /// The scope in which the flows of one side of the element run, in [`ProcessGraph::elements`]. It is the element's own but for an event on the edge of a
    /// sub-process: what leads to a start event there, and what leaves an intermediate or an end event, is outside the sub-process.
    pub(crate) fn scope_on(&self, element: usize, side: Side) -> Option<usize> {
        let of = self.elements.get(element)?;
        let (Some(sub_process), ElementKind::Event { position, .. }) = (self.on_edge_of(element), of.kind) else { return of.scope };
        let is_outside = match position {
            Position::Start | Position::StartNonInterrupting => side == Side::Incoming,
            Position::Intermediate | Position::IntermediateNonInterrupting | Position::IntermediateThrowing | Position::End => side == Side::Outgoing,
        };
        if is_outside { self.elements.get(sub_process)?.scope } else { Some(sub_process) }
    }
}

/// For each event of `elements`, which are at `at`, that is glued to an activity that takes events: the places of both.
pub(super) fn glued(reader: &Reader<'_>, elements: &[Element], at: &[ShapeRef], glue: &Glue) -> HashMap<usize, usize> {
    let takes_events = |place: &usize| elements.get(*place).is_some_and(|element| element.kind.takes_events());
    let events = elements.iter().zip(at).enumerate().filter(|(_, (element, _))| matches!(element.kind, ElementKind::Event { .. }));
    events.filter_map(|(event, (element, at))| Some((event, by_glue(reader, element.shape, at, glue).filter(takes_events)?))).collect()
}

/// Says of each of `elements`, which are at `at`, where it stands, and gives the pools and the lanes of the page. `glued` is what [`glued`] gives.
pub(super) fn stand(
    reader: &Reader<'_>,
    page: u32,
    elements: &mut [Element],
    at: &[ShapeRef],
    glued: &HashMap<usize, usize>,
) -> Result<Pools, Problem> {
    if elements.is_empty() {
        return Ok(Pools::default());
    }
    let mut holding = Holding::read(reader, page)?;
    // Only a shape of the page's own list holds others and is held. The first of an `ID` a hostile page repeats is the one that counts.
    let mut top: HashMap<u32, usize> = HashMap::new();
    for (place, element) in elements.iter().enumerate().filter(|(_, element)| !element.is_member) {
        top.entry(element.shape).or_insert(place);
    }
    let kinds: Vec<ElementKind> = elements.iter().map(|element| element.kind).collect();
    let kind_at = |place: usize| kinds.get(place).copied();
    let shapes = reader.doc().page(page).map(|page| &page.shapes);
    let mut held: Vec<Held> = Vec::with_capacity(elements.len());
    for (place, (element, at)) in elements.iter_mut().zip(at).enumerate() {
        // A member of a group stands where its outermost group does.
        let outermost = at.path.first().and_then(|first| shapes?.get(usize::try_from(*first).ok()?)).map(|shape| shape.id);
        let Some(outermost) = outermost else {
            held.push(Held::default());
            continue;
        };
        let above = holding.upward(outermost)?;
        let own = (!element.is_member).then_some(element.shape);
        let others = || above.iter().copied().filter(|id| Some(*id) != own);
        let sub_process = |id: u32| top.get(&id).copied().filter(|place| kind_at(*place).is_some_and(ElementKind::is_expanded));
        element.scope = others().find_map(sub_process);
        let lane = others().find(|id| holding.is_lane(*id));
        let frame = holding.frame_among(&above)?;
        held.push(Held { frame, lane });
        if matches!(element.kind, ElementKind::Event { .. }) {
            let edges = if element.is_member || above.is_empty() { Vec::new() } else { holding.edges(element.shape)? };
            let on_edge = edges.into_iter().find_map(sub_process);
            element.attached_to = on_edge.or_else(|| glued.get(&place).copied());
        }
    }
    let frames: Vec<u32> = held.iter().filter_map(|held| held.frame).collect();
    let lanes: Vec<u32> = held.iter().filter_map(|held| held.lane).collect();
    let pools = Pools::read(reader, &mut holding, frames, &lanes)?;
    for (element, held) in elements.iter_mut().zip(held) {
        element.pool = held.frame.and_then(|frame| pools.pool_of(frame));
        element.lane = held.lane.and_then(|lane| pools.lane_of(lane));
    }
    Ok(pools)
}

/// The element that the event `shape`, which is at `at`, is glued to and names in its cells.
fn by_glue(reader: &Reader<'_>, shape: u32, at: &ShapeRef, glue: &Glue) -> Option<usize> {
    let held = glue.held.get(&shape)?;
    let event = reader.resolver().shape(at)?;
    glue.reached.get(&held.to).copied().flatten().filter(|_| held.holds(event))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/graph/place/tests.rs"]
mod tests;
