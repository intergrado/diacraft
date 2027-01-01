//! The order in which a process is told: a branch to its end, and what follows a join after all its branches (ours).

use std::collections::HashMap;

use diacraft_bpmn::model::{LinkKind, Position, Trigger};

use super::ProcessGraph;
use super::kind::ElementKind;
use super::place::Side;

/// Where a set of elements that are told together stands: in a sub-process, or in a pool and in no sub-process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Part {
    Scope(usize),
    Pool(Option<usize>),
}

impl ProcessGraph {
    /// The events, activities and gateways of the page in the order the process flows, in [`ProcessGraph::elements`], each once. The pools come in the order they were added, then
    /// the pool without a boundary. The elements of an expanded sub-process follow it, in an order of their own; an event on its edge stands beside it. "Added first" is the
    /// smaller shape `ID`, so that a shape brought to the front keeps its place.
    pub(crate) fn in_flow_order(&self) -> Vec<usize> {
        let mut parts: HashMap<Part, Vec<usize>> = HashMap::new();
        for (element, of) in self.elements.iter().enumerate().filter(|(_, of)| of.kind.is_flow_object()) {
            parts.entry(self.told_in(element).map_or(Part::Pool(of.pool), Part::Scope)).or_default().push(element);
        }
        let mut pools: Vec<usize> = (0..self.pools.len()).collect();
        pools.sort_by_key(|pool| self.pools.get(*pool).map(|pool| pool.shape));
        let mut told = Vec::new();
        // What is still to be told, the next one last: an element, and after it what stands inside it.
        let mut left: Vec<usize> = Vec::new();
        for pool in pools.into_iter().map(Some).chain([None]) {
            left.extend(self.in_order(parts.remove(&Part::Pool(pool)).unwrap_or_default()).into_iter().rev());
            while let Some(element) = left.pop() {
                told.push(element);
                left.extend(self.in_order(parts.remove(&Part::Scope(element)).unwrap_or_default()).into_iter().rev());
            }
        }
        told
    }

    /// The sub-process in which the element is told. An event on the edge of one is told beside it, where the flow of its outer side runs.
    pub(crate) fn told_in(&self, element: usize) -> Option<usize> {
        self.scope_on(element, if self.is_start(element) { Side::Incoming } else { Side::Outgoing })
    }

    fn is_start(&self, element: usize) -> bool {
        let kind = self.elements.get(element).map(|of| of.kind);
        matches!(kind, Some(ElementKind::Event { position: Position::Start | Position::StartNonInterrupting, .. }))
    }

    /// The elements `of` one part in the order they flow.
    fn in_order(&self, mut of: Vec<usize>) -> Vec<usize> {
        of.sort_by_key(|element| self.elements.get(*element).map(|of| of.shape));
        let place_of: HashMap<usize, usize> = of.iter().enumerate().map(|(place, element)| (*element, place)).collect();
        let catching = self.catching_links(&of);
        let mut next: Vec<Vec<usize>> = vec![Vec::new(); of.len()];
        let mut lead = |from: Option<&usize>, to: Option<&usize>| {
            if let Some((from, to)) = from.zip(to)
                && let Some(next) = next.get_mut(*from)
            {
                next.push(*to);
            }
        };
        for (place, element) in of.iter().enumerate() {
            let flows = self.outgoing(*element).iter().filter_map(|flow| self.flows.get(*flow));
            for to in flows.filter(|flow| matches!(flow.kind, LinkKind::Sequence(_))).filter_map(|flow| flow.to?.element) {
                // A flow to a start event on the edge of a sub-process leads to the sub-process.
                let to = self.on_edge_of(to).filter(|_| self.is_start(to)).unwrap_or(to);
                lead(Some(&place), place_of.get(&to));
            }
            let Some(of) = self.elements.get(*element) else { continue };
            if let Some(activity) = of.attached_to {
                lead(place_of.get(&activity), Some(&place));
            }
            if matches!(of.kind, ElementKind::Event { position: Position::IntermediateThrowing, trigger: Trigger::Link }) {
                lead(Some(&place), catching.get(of.name.as_str()));
            }
        }
        let starts: Vec<bool> = of.iter().map(|element| self.is_start(*element) && self.on_edge_of(*element).is_none()).collect();
        along(&mut next, &starts).into_iter().filter_map(|place| of.get(place).copied()).collect()
    }

    /// The first added of the catching link events of each name, by its place in `of`.
    fn catching_links(&self, of: &[usize]) -> HashMap<&str, usize> {
        let mut catching = HashMap::new();
        for (place, event) in of.iter().enumerate().filter_map(|(place, element)| Some((place, self.elements.get(*element)?))) {
            let is_catching = matches!(
                event.kind,
                ElementKind::Event { position: Position::Intermediate | Position::IntermediateNonInterrupting, trigger: Trigger::Link }
            );
            if is_catching && !event.name.is_empty() {
                catching.entry(event.name.as_str()).or_insert(place);
            }
        }
        catching
    }
}

/// The places 0 to the length of `next`, each once, in the order they are told. `next` holds the places each leads to, and `starts` says from which the walk sets out; a place
/// is smaller the earlier its element was added. A place that is not there leads nowhere.
///
/// It is a walk in depth whose finished places are turned round. Of several places it takes the latest first, so that turned round the earliest comes first. After what the
/// starts reach stand those that no place leads to, with what they lead to, and last what is left, such as a ring, walked from the earliest until none is.
fn along(next: &mut [Vec<usize>], starts: &[bool]) -> Vec<usize> {
    let mut is_led_to = vec![false; next.len()];
    for to in next.iter().flatten() {
        if let Some(led_to) = is_led_to.get_mut(*to) {
            *led_to = true;
        }
    }
    for places in next.iter_mut() {
        places.sort_unstable();
    }
    let all = 0..next.len();
    let is_start = |place: &usize| starts.get(*place).copied().unwrap_or_default();
    let is_first = |place: &usize| !is_led_to.get(*place).copied().unwrap_or_default();
    let mut met = vec![false; next.len()];
    let mut told = Vec::with_capacity(next.len());
    let mut tell = |roots: &mut dyn Iterator<Item = usize>| {
        let mut finished = Vec::new();
        for root in roots {
            walk(next, root, &mut met, &mut finished);
        }
        told.extend(finished.into_iter().rev());
    };
    tell(&mut all.clone().rev().filter(is_start));
    tell(&mut all.clone().rev().filter(is_first));
    for root in all {
        tell(&mut std::iter::once(root));
    }
    told
}

/// Walks from `root` in depth, the latest next place first, over places not `met` before, and puts each in `finished` when all it leads to is there. No recursion.
fn walk(next: &[Vec<usize>], root: usize, met: &mut [bool], finished: &mut Vec<usize>) {
    let mut way: Vec<(usize, usize)> = Vec::new();
    let mut coming = Some(root);
    loop {
        if let Some(place) = coming.take()
            && let Some(met) = met.get_mut(place).filter(|met| !**met)
        {
            *met = true;
            way.push((place, next.get(place).map_or(0, Vec::len)));
        }
        let Some((place, left)) = way.last_mut() else { return };
        match left.checked_sub(1) {
            Some(at) => {
                *left = at;
                coming = next.get(*place).and_then(|places| places.get(at)).copied();
            }
            None => {
                finished.push(*place);
                way.pop();
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/graph/order/tests.rs"]
mod tests;
