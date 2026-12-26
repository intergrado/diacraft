//! Whether BPMN allows what a command is about to do to a flow.
//!
//! A refusal is a [`Problem`] that holds the flow. Each question reads the page as a process once, and not at all where no flow and no BPMN element is asked about. A page with more on it
//! than a process is read with is not tested, and the answer's notes say so.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use super::bpmn_page::is_bpmn_page;
use super::graph::{self, Connector, ProcessGraph, Reached};
use super::may_join::{FlowKind, Fresh, Joined, Refusal, first_allowed, may_join};
use super::new_flow::words_of;
use crate::draw::{EndGlue, Problem, Reader, Which, connector_info, require_shape_indexed};

/// What is said of a flow on a page that is not tested.
const TOO_LARGE: &str = crate::said!("This page is too large for the BPMN check of flows.");

/// What is said of a shape that AutoConnect made beside its source's pool and not in it.
const OUTSIDE_THE_POOL: &str = crate::said!("The new shape lies outside the pool.");

/// The most sub-processes looked at upward from a shape.
const MAX_SCOPES: usize = 64;

/// What a new connector is to be.
#[derive(Debug, Default)]
pub(crate) struct NewFlow {
    /// The kind of flow; `None` for a plain connector.
    pub(crate) kind: Option<FlowKind>,
    /// What a person is told of it.
    pub(crate) notes: Vec<String>,
}

/// What BPMN says to flows that are to be turned round.
#[derive(Debug, Default)]
pub(crate) struct Turned {
    /// The flows that are to stay as they are, in the order of the page.
    pub(crate) forbidden: Vec<(u32, Refusal)>,
    pub(crate) notes: Vec<String>,
}

/// Asks for a new connector between the shapes `ends`, its begin first; `None` for a loose end. A pair that BPMN joins by no flow is refused, and without `check` it is a sequence flow with the
/// refusal's words in its notes.
pub(crate) fn new_flow(doc: &Document, page: u32, ends: [Option<u32>; 2], check: bool) -> Result<NewFlow, Problem> {
    if !may_be_a_flow(doc, page, ends)? {
        return Ok(NewFlow::default());
    }
    let Ok(graph) = ProcessGraph::read(doc, page) else { return Ok(untested()) };
    let [from, to] = joined_at(&graph, doc, page, ends)?;
    decided(&graph, from, to, check)
}

/// What the two ends `ends` of a new flow are at, the begin first; `None` for a loose end.
fn joined_at(graph: &ProcessGraph, doc: &Document, page: u32, [from, to]: [Option<u32>; 2]) -> Result<[Joined; 2], Problem> {
    let at = |end: Option<u32>| end.map_or(Ok(Joined::Loose), |id| Joined::of_shape(graph, doc, page, id));
    Ok([at(from)?, at(to)?])
}

/// Why [`new_flow`] would refuse a new connector between `ends`, on the page that `graph` was read from; `None` where it would not.
pub(super) fn refused_new(graph: &ProcessGraph, doc: &Document, page: u32, ends: [Option<u32>; 2]) -> Result<Option<Refusal>, Problem> {
    let [from, to] = joined_at(graph, doc, page, ends)?;
    Ok(refused_pair(graph, from, to))
}

/// Why no kind of flow joins `from` to `to`; `None` where one does, and where an end is at a shape that is no BPMN element.
pub(super) fn refused_pair(graph: &ProcessGraph, from: Joined, to: Joined) -> Option<Refusal> {
    if [from, to].contains(&Joined::Plain) {
        return None;
    }
    first_allowed(graph, from, to).err()
}

/// [`new_flow`] from the shape `from` to the shape `made`, which the same command has just put beside it: what it still lacks is asked of nobody yet.
pub(crate) fn flow_to_new_shape(doc: &Document, page: u32, from: u32, made: u32, check: bool) -> Result<NewFlow, Problem> {
    if !may_be_a_flow(doc, page, [Some(from), Some(made)])? {
        return Ok(NewFlow::default());
    }
    let Ok(graph) = ProcessGraph::read(doc, page) else { return Ok(untested()) };
    let source = Joined::of_shape(&graph, doc, page, from)?;
    let (to, is_outside) = just_made(&graph, source, Joined::of_shape(&graph, doc, page, made)?);
    let mut flow = decided(&graph, source, to, check)?;
    // What is no sequence flow may leave a pool.
    if is_outside && flow.kind == Some(FlowKind::Sequence) {
        flow.notes.push(OUTSIDE_THE_POOL.to_owned());
    }
    Ok(flow)
}

/// Asks whether the end `which` of the connector `id` may go to the shape `target`; `None` for a place on the paper. It is asked by the kind that the flow has. → what is to be noted.
///
/// Nothing is asked of a plain line, of an end let go on the paper, and of one put back on the shape that it is at.
pub(crate) fn moved_end(doc: &Document, page: u32, id: u32, which: Which, target: Option<u32>, check: bool) -> Result<Vec<String>, Problem> {
    let Some(target) = target else { return Ok(Vec::new()) };
    if !is_asked_of_end(doc, page, id, which, target)? {
        return Ok(Vec::new());
    }
    let Ok(graph) = ProcessGraph::read(doc, page) else { return Ok(vec![TOO_LARGE.to_owned()]) };
    let refused = refused_end(&graph, doc, page, id, which, target)?;
    passed(refused.map_or(Ok(()), Err), check)
}

/// Whether moving the end `which` of the connector `id` onto the shape `target` is a question: not for a plain line, for a shape that is no element, or for the shape that the end is at.
pub(super) fn is_asked_of_end(doc: &Document, page: u32, id: u32, which: Which, target: u32) -> Result<bool, Problem> {
    let at = require_shape_indexed(doc, page, id)?;
    let reader = Reader::new(doc);
    if graph::flow_kind(&reader, &at).is_none() || !is_in_an_element(&reader, page, target)? {
        return Ok(false);
    }
    let info = connector_info(doc, page, id);
    let is_at = match which {
        Which::Begin => info.begin,
        Which::End => info.end,
    };
    Ok(is_at.map(EndGlue::shape) != Some(target))
}

/// Why [`moved_end`] would refuse the end `which` of the flow `id` on the shape `target`, on the page that `graph` was read from; `None` where it would not.
pub(super) fn refused_end(graph: &ProcessGraph, doc: &Document, page: u32, id: u32, which: Which, target: u32) -> Result<Option<Refusal>, Problem> {
    let Some(flow) = flow_at(graph, id) else { return Ok(None) };
    let target = Joined::of_shape(graph, doc, page, target)?;
    let [from, to] = match (which, ends_of(flow)) {
        (Which::Begin, [_, to]) => [target, to],
        (Which::End, [from, _]) => [from, target],
    };
    Ok(may_join(graph, flow.kind.into(), from, to, Some(id)).err())
}

/// Asks of each flow among the connectors `ids` whether it may run the other way. Without `check` all of them may, and the notes say what they break.
pub(crate) fn turned(doc: &Document, page: u32, ids: &[u32], check: bool) -> Result<Turned, Problem> {
    let reader = Reader::new(doc);
    let is_flow = |id: &u32| require_shape_indexed(doc, page, *id).is_ok_and(|at| graph::flow_kind(&reader, &at).is_some());
    let asked: HashSet<u32> = ids.iter().copied().filter(is_flow).collect();
    let mut turned = Turned::default();
    if asked.is_empty() {
        return Ok(turned);
    }
    let Ok(graph) = ProcessGraph::read(doc, page) else { return Ok(Turned { notes: vec![TOO_LARGE.to_owned()], ..turned }) };
    for flow in graph.flows.iter().filter(|flow| asked.contains(&flow.shape)) {
        let [from, to] = ends_of(flow);
        let Err(refusal) = may_join(&graph, flow.kind.into(), to, from, Some(flow.shape)) else { continue };
        let words = refusal.reason.words();
        if check {
            turned.forbidden.push((flow.shape, refusal));
        } else if !turned.notes.iter().any(|note| note == words) {
            turned.notes.push(words.to_owned());
        }
    }
    Ok(turned)
}

/// Asks whether the flow `id` may be of the kind `kind`, as its menu offers. → what is to be noted. An association is never refused, and nothing is asked of a kind that the flow has.
pub(crate) fn changed_kind(doc: &Document, page: u32, id: u32, kind: FlowKind) -> Result<Vec<String>, Problem> {
    let at = require_shape_indexed(doc, page, id)?;
    let has = graph::flow_kind(&Reader::new(doc), &at).map(FlowKind::from);
    if matches!(kind, FlowKind::Association(_)) || has == Some(kind) {
        return Ok(Vec::new());
    }
    let Ok(graph) = ProcessGraph::read(doc, page) else { return Ok(vec![TOO_LARGE.to_owned()]) };
    let Some(flow) = flow_at(&graph, id) else { return Ok(Vec::new()) };
    let [from, to] = ends_of(flow);
    passed(may_join(&graph, kind, from, to, Some(id)), true)
}

/// Whether the flow `flow`, of the page that `graph` was read from, may become one of the kind `kind`: both of its ends are at shapes, and BPMN joins them by that kind.
pub(crate) fn may_become(graph: &ProcessGraph, flow: &Connector, kind: FlowKind) -> bool {
    let [from, to] = ends_of(flow);
    flow.from.is_some() && flow.to.is_some() && may_join(graph, kind, from, to, Some(flow.shape)).is_ok()
}

/// Asks whether the shape `by` may split the connector `id`: both parts are flows of its kind, the one into the shape and the one out of it. `is_new` says that the command which asks
/// has made the shape. A page that is not tested is no reason to refuse.
pub(crate) fn split(doc: &Document, page: u32, id: u32, by: u32, is_new: bool) -> Result<(), Problem> {
    let at = require_shape_indexed(doc, page, id)?;
    let reader = Reader::new(doc);
    if graph::flow_kind(&reader, &at).is_none() || !is_in_an_element(&reader, page, by)? {
        return Ok(());
    }
    let Ok(mut graph) = ProcessGraph::read(doc, page) else { return Ok(()) };
    let Some(place) = graph.flows.iter().position(|flow| flow.shape == id) else { return Ok(()) };
    let Some(flow) = graph.flows.get(place) else { return Ok(()) };
    let (kind, [from, to]) = (FlowKind::from(flow.kind), ends_of(flow));
    let middle = Joined::of_shape(&graph, doc, page, by)?;
    let made = if is_new { new_where_it_stands(&graph, middle) } else { middle };
    may_join(&graph, kind, from, made, Some(id)).map_err(Problem::forbidden)?;
    // The second part is asked about as the page is with the first.
    if let (Joined::Element(element), Some(flow)) = (middle, graph.flows.get_mut(place)) {
        flow.to = Some(Reached { element: Some(element), shape: by });
    }
    may_join(&graph, kind, made, to, None).map_err(Problem::forbidden)
}

/// Whether BPMN joins the shape `from` by some flow to the shape that is asked about, each a shape of the page's own list. The page is read once, and only where `from` is an element.
pub(crate) fn joined_from(doc: &Document, page: u32, from: u32) -> impl Fn(u32) -> bool {
    let is_an_element = is_in_an_element(&Reader::new(doc), page, from).unwrap_or(false);
    let graph = is_an_element.then(|| ProcessGraph::read(doc, page).ok()).flatten();
    let places: HashMap<u32, usize> =
        graph.iter().flat_map(|graph| graph.elements.iter().enumerate()).map(|(place, element)| (element.shape, place)).collect();
    move |to| {
        let (Some(graph), Some(from), Some(to)) = (&graph, places.get(&from), places.get(&to)) else { return true };
        first_allowed(graph, Joined::Element(*from), Joined::Element(*to)).is_ok()
    }
}

/// Whether the shape `id`, or a group that it is in, is a BPMN element.
pub(crate) fn is_in_an_element(reader: &Reader<'_>, page: u32, id: u32) -> Result<bool, Problem> {
    let mut at = require_shape_indexed(reader.doc(), page, id)?;
    while !at.path.is_empty() {
        if graph::is_element(reader, &at) {
            return Ok(true);
        }
        at.path.pop();
    }
    Ok(false)
}

/// Whether a connector between `ends` is on a BPMN page with neither end at a shape that is no BPMN element. It reads the shapes at the two ends, and the page only where both are loose: an
/// element at an end makes the page a BPMN page.
pub(super) fn may_be_a_flow(doc: &Document, page: u32, ends: [Option<u32>; 2]) -> Result<bool, Problem> {
    let reader = Reader::new(doc);
    let mut is_joined = false;
    for id in ends.into_iter().flatten() {
        if !is_in_an_element(&reader, page, id)? {
            return Ok(false);
        }
        is_joined = true;
    }
    Ok(is_joined || is_bpmn_page(doc, page))
}

/// The first kind that BPMN allows between the two, with its words.
fn decided(graph: &ProcessGraph, from: Joined, to: Joined, check: bool) -> Result<NewFlow, Problem> {
    if [from, to].contains(&Joined::Plain) {
        return Ok(NewFlow::default());
    }
    match first_allowed(graph, from, to) {
        Ok(kind) => Ok(NewFlow { kind: Some(kind), notes: words_of(kind).map(str::to_owned).into_iter().collect() }),
        Err(refusal) => Ok(NewFlow { kind: Some(refusal.kind), notes: passed(Err(refusal), check)? }),
    }
}

/// The flow of a page that is not tested.
fn untested() -> NewFlow {
    NewFlow { kind: Some(FlowKind::Sequence), notes: vec![TOO_LARGE.to_owned()] }
}

/// What is noted of a flow that was asked about: nothing of one that is allowed, and without `check` the words of a refusal.
fn passed(answer: Result<(), Refusal>, check: bool) -> Result<Vec<String>, Problem> {
    match answer {
        Ok(()) => Ok(Vec::new()),
        Err(refusal) if check => Err(Problem::forbidden(refusal)),
        Err(refusal) => Ok(vec![refusal.reason.words().to_owned()]),
    }
}

/// What the end at the new shape `made` is at, and whether the shape is outside the pool of `from`. It counts as in the pool and the sub-process of `from`, unless it stands in others.
fn just_made(graph: &ProcessGraph, from: Joined, made: Joined) -> (Joined, bool) {
    let (Joined::Element(source), Joined::Element(at)) = (from, made) else { return (made, false) };
    let Some(element) = graph.elements.get(at) else { return (made, false) };
    let beside = Fresh::beside(graph, source, element.kind);
    // A sub-process that holds that of the source is no other one: the shape hangs over the edge of the inner one.
    let scope = element.scope.filter(|scope| !is_inside(graph, beside.scope, *scope)).or(beside.scope);
    let made = Fresh { pool: element.pool.or(beside.pool), scope, ..beside };
    (Joined::Fresh(made), element.pool.is_none() && beside.pool.is_some())
}

/// What an end at the new shape `made` is at, where nothing but its own place says where it stands.
fn new_where_it_stands(graph: &ProcessGraph, made: Joined) -> Joined {
    let Joined::Element(at) = made else { return made };
    graph.elements.get(at).map_or(made, |element| Joined::Fresh(Fresh { kind: element.kind, pool: element.pool, scope: element.scope }))
}

/// Whether the scope `scope` is the sub-process `outer` or in it.
fn is_inside(graph: &ProcessGraph, scope: Option<usize>, outer: usize) -> bool {
    std::iter::successors(scope, |scope| graph.elements.get(*scope)?.scope).take(MAX_SCOPES).any(|scope| scope == outer)
}

fn flow_at(graph: &ProcessGraph, id: u32) -> Option<&Connector> {
    graph.flows.iter().find(|flow| flow.shape == id)
}

/// What the two ends of a flow of the page are at, the begin first.
fn ends_of(flow: &Connector) -> [Joined; 2] {
    let at = |end: Option<Reached>| end.map_or(Joined::Loose, |reached| reached.element.map_or(Joined::Plain, Joined::Element));
    [at(flow.from), at(flow.to)]
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/flow_gate/tests.rs"]
mod tests;
