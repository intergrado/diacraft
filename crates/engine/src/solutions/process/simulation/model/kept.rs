//! What a run takes of one page, worked out once however often the page is used.

use diacraft_bpmn::model::{Condition, LinkKind, Position};
use diacraft_sim::{FlowRule, Kind, NodeId};

use super::kind;
use crate::solutions::process::graph::{Boundary, Connector, Element, ElementKind, ProcessGraph, Side};
use crate::solutions::process::simulation::left_out::LeftOut;
use crate::solutions::process::simulation::pages::Page;

/// The elements and flows of a page that a run takes. The places of nodes are places in `nodes`.
#[derive(Debug, Default)]
pub(super) struct Kept {
    pub(super) nodes: Vec<KeptNode>,
    pub(super) flows: Vec<KeptFlow>,
    pub(super) messages: Vec<(usize, usize)>,
    pub(super) notes: Vec<LeftOut>,
}

/// An element that a run takes.
#[derive(Debug)]
pub(super) struct KeptNode {
    /// Its place in the graph of the page.
    pub(super) element: usize,
    /// The sub-process on the same page that holds it.
    pub(super) parent: Option<usize>,
    /// The pool of the outermost element that holds it, in the graph of the page.
    pub(super) pool: Option<usize>,
    /// A place of a node in it is one in the list of this page.
    pub(super) kind: Kind,
}

/// A sequence flow that a run takes.
#[derive(Debug)]
pub(super) struct KeptFlow {
    /// Its place in the graph of the page.
    pub(super) flow: usize,
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) rule: FlowRule,
}

/// What holds an element, on whose edge it waits or in which it stands.
enum Holder {
    Nothing,
    Element(usize),
    /// A call activity: what is drawn in it is no part of the run.
    CallActivity,
}

/// What a run takes of `page`. `is_first` says that the page is the one the run starts from, so that its pools are processes: on the page of a sub-process everything is in one.
pub(super) fn of(page: &Page, is_first: bool) -> Kept {
    let graph = &page.graph;
    let roots = roots(page);
    let mut places: Vec<Option<usize>> = vec![None; graph.elements.len()];
    for (count, (place, _)) in places.iter_mut().zip(&roots).filter(|(_, root)| root.is_some()).enumerate() {
        *place = Some(count);
    }
    let place = |element: usize| places.get(element).copied().flatten();
    let mut kept = Kept::default();
    for (at, (element, root)) in graph.elements.iter().zip(&roots).enumerate() {
        crate::tally::core::model_step();
        let Some(root) = root else { continue };
        let host = waits_on(graph, at).and_then(place).and_then(|host| u32::try_from(host).ok()).map(NodeId);
        let has_content = page.holds.get(at).copied().unwrap_or(false) || page.content.get(at).copied().flatten().is_some();
        // Each element with a root is one that has a kind.
        let kind = kind::of(element, host, has_content).unwrap_or(Kind::Activity(diacraft_sim::Activity::default()));
        let pool = graph.elements.get(*root).and_then(|root| root.pool).filter(|_| is_first);
        kept.nodes.push(KeptNode { element: at, parent: parent(graph, at).and_then(place), pool, kind });
    }
    for (at, flow) in graph.flows.iter().enumerate() {
        crate::tally::core::model_step();
        keep_flow(graph, &place, at, flow, &mut kept);
    }
    kept
}

/// Takes the flow `flow` when it leads from one element of the run to another in the same process and sub-process, and says so when it does not.
fn keep_flow(graph: &ProcessGraph, place: &impl Fn(usize) -> Option<usize>, at: usize, flow: &Connector, kept: &mut Kept) {
    let rule = match flow.kind {
        LinkKind::Sequence(Condition::None) => Some(FlowRule::Always),
        LinkKind::Sequence(Condition::Default) => Some(FlowRule::Default),
        LinkKind::Sequence(Condition::Expression) => Some(FlowRule::Condition),
        LinkKind::Message => None,
        LinkKind::Association(_) | LinkKind::Data => return,
    };
    let drawn = [flow.from, flow.to].map(|end| end.and_then(|end| end.element));
    let kind = |end: Option<usize>| end.and_then(|end| graph.elements.get(end)).map(|element| element.kind);
    // The edge of a pool stands for a process that nobody has drawn.
    if rule.is_none() && drawn.iter().any(|end| matches!(kind(*end), Some(ElementKind::Pool | ElementKind::Lane))) {
        return;
    }
    let led = |end: Option<usize>, side: Side| end.map(|end| if rule.is_some() { led_to(graph, end, side) } else { end });
    let ends = [led(drawn[0], Side::Outgoing), led(drawn[1], Side::Incoming)];
    let nodes = ends.map(|end| end.and_then(place));
    let leaves_out = |end: Option<usize>, node: Option<usize>| node.is_none() && kind(end).is_some_and(ElementKind::is_flow_object);
    match (rule, nodes) {
        (None, [Some(from), Some(to)]) => kept.messages.push((from, to)),
        (Some(rule), [Some(from), Some(to)]) if !crosses(graph, ends, &kept.nodes, [from, to]) => {
            kept.flows.push(KeptFlow { flow: at, from, to, rule });
        }
        // Both its ends are drawn and are no part of the run, so neither is the flow.
        (_, [None, None]) if leaves_out(ends[0], nodes[0]) && leaves_out(ends[1], nodes[1]) => {}
        _ => {
            let element = |end: usize| ends.get(end).copied().flatten().filter(|at| place(*at).is_some()).and_then(|at| graph.elements.get(at));
            kept.notes.push(LeftOut::flow(graph.page, flow, element(0), element(1)));
        }
    }
}

/// What a sequence flow at the element `at` leads to or from. An event on the edge of a sub-process that is drawn as a part of its content joins what is outside for the sub-process.
fn led_to(graph: &ProcessGraph, at: usize, side: Side) -> usize {
    let position = match graph.elements.get(at).map(|element| element.kind) {
        Some(ElementKind::Event { position, .. }) => position,
        _ => return at,
    };
    let stands_for = match side {
        Side::Incoming => matches!(position, Position::Start | Position::StartNonInterrupting),
        Side::Outgoing => matches!(position, Position::IntermediateThrowing | Position::End),
    };
    graph.on_edge_of(at).filter(|_| stands_for).unwrap_or(at)
}

/// Whether a sequence flow between two elements would leave a process or a sub-process. What leads to a waiting event on the edge of a sub-process comes from inside it.
fn crosses(graph: &ProcessGraph, ends: [Option<usize>; 2], nodes: &[KeptNode], [from, to]: [usize; 2]) -> bool {
    let scope = |at: usize| nodes.get(at).map(|node| (node.parent, node.pool));
    let is_inside = ends[1].is_some_and(|to| waits_on(graph, to).is_some() && graph.on_edge_of(to).is_some());
    is_inside || scope(from) != scope(to)
}

/// For each element the outermost one that holds it, itself when nothing does, and `None` for one that is no part of the run. What stands in a ring of holders is none.
fn roots(page: &Page) -> Vec<Option<usize>> {
    let graph = &page.graph;
    let only_associated = only_associated(graph);
    let takes_part = |at: usize| {
        let is_run = graph.elements.get(at).is_some_and(|element| kind::of(element, None, false).is_some());
        is_run && !only_associated.get(at).copied().unwrap_or(false) && !is_edge_of_nothing(page, at)
    };
    let mut known: Vec<Option<Option<usize>>> = vec![None; graph.elements.len()];
    for start in 0..graph.elements.len() {
        let mut way = Vec::new();
        let mut at = start;
        let root = loop {
            crate::tally::core::model_step();
            let Some(mark) = known.get_mut(at) else { break None };
            if let Some(root) = *mark {
                break root;
            }
            // Whoever comes here again on this way has gone in a ring.
            *mark = Some(None);
            way.push(at);
            if !takes_part(at) {
                break None;
            }
            match holder(graph, at) {
                Holder::Nothing => break Some(at),
                Holder::Element(next) => at = next,
                Holder::CallActivity => break None,
            }
        };
        for at in way {
            if let Some(mark) = known.get_mut(at) {
                *mark = Some(root);
            }
        }
    }
    known.into_iter().map(Option::flatten).collect()
}

/// Whether the element is a start, a throwing or an end event on the edge of a sub-process in which nothing stands. The sub-process is one piece of work then, and the flows of the event are its own.
fn is_edge_of_nothing(page: &Page, at: usize) -> bool {
    let sub_process = page.graph.on_edge_of(at).filter(|_| waits_on(&page.graph, at).is_none());
    sub_process.is_some_and(|sub_process| !page.holds.get(sub_process).copied().unwrap_or(false))
}

fn holder(graph: &ProcessGraph, at: usize) -> Holder {
    let held_by = waits_on(graph, at).or_else(|| graph.elements.get(at)?.scope);
    match held_by.map(|holder| (holder, graph.elements.get(holder).map(|of| of.kind))) {
        None => Holder::Nothing,
        Some((_, Some(ElementKind::SubProcess { boundary: Boundary::Call, .. }))) if waits_on(graph, at).is_none() => Holder::CallActivity,
        Some((holder, _)) => Holder::Element(holder),
    }
}

/// The sub-process that the element `at` stands in, in the graph. An event on an edge stands beside what it waits on.
fn parent(graph: &ProcessGraph, at: usize) -> Option<usize> {
    graph.elements.get(waits_on(graph, at).unwrap_or(at))?.scope
}

/// The activity on whose edge the element `at` waits for something to happen.
fn waits_on(graph: &ProcessGraph, at: usize) -> Option<usize> {
    let waits = |element: &&Element| {
        matches!(element.kind, ElementKind::Event { position: Position::Intermediate | Position::IntermediateNonInterrupting, .. })
    };
    graph.elements.get(at).filter(waits)?.attached_to
}

/// For each element whether an association from an event, an activity or a gateway leads to it, and no other flow is at it: what is done to take work back.
fn only_associated(graph: &ProcessGraph) -> Vec<bool> {
    let mut is_led_to = vec![false; graph.elements.len()];
    let mut has_flow = vec![false; graph.elements.len()];
    let is_run = |at: usize| graph.elements.get(at).is_some_and(|element| element.kind.is_flow_object());
    for flow in &graph.flows {
        let ends = [flow.from, flow.to].map(|end| end.and_then(|end| end.element));
        match flow.kind {
            LinkKind::Sequence(_) | LinkKind::Message => {
                for end in ends.into_iter().flatten() {
                    if let Some(has) = has_flow.get_mut(end) {
                        *has = true;
                    }
                }
            }
            LinkKind::Association(_) | LinkKind::Data => {
                if let [Some(from), Some(to)] = ends
                    && is_run(from)
                    && let Some(is) = is_led_to.get_mut(to)
                {
                    *is = true;
                }
            }
        }
    }
    is_led_to.into_iter().zip(has_flow).map(|(is_led_to, has_flow)| is_led_to && !has_flow).collect()
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/model/kept/tests.rs"]
mod tests;
