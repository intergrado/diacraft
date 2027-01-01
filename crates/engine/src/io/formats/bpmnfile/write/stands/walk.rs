//! The walk over a page's graph that finds for every element, pool and lane what of the file holds it.

use std::collections::HashMap;

use super::{Stand, attached_to};
use crate::solutions::process::graph::{Boundary, Element, ElementKind, Lane, Pool, ProcessGraph};

/// The graph with what is asked of it again and again.
pub(super) struct Walk<'g> {
    graph: &'g ProcessGraph,
    /// Whether each element is in the file.
    in_file: Vec<bool>,
    /// Whether each element is an expanded sub-process of the file, which holds what stands in it.
    holds: Vec<bool>,
    /// The first element of each `ID`, a member of a group left out.
    own: HashMap<u32, usize>,
}

impl<'g> Walk<'g> {
    pub(super) fn new(graph: &'g ProcessGraph, is_hidden: &impl Fn(u32) -> bool) -> Walk<'g> {
        let in_file: Vec<bool> = graph.elements.iter().map(|element| element.kind != ElementKind::Unknown && !is_hidden(element.shape)).collect();
        let holds = graph.elements.iter().zip(&in_file).map(|(element, in_file)| *in_file && holds_shapes(element.kind)).collect();
        let mut own = HashMap::new();
        for (at, element) in graph.elements.iter().enumerate().filter(|(_, element)| !element.is_member) {
            own.entry(element.shape).or_insert(at);
        }
        Walk { graph, in_file, holds, own }
    }

    pub(super) fn pools(&self, is_hidden: &impl Fn(u32) -> bool) -> Vec<Option<Stand>> {
        let first = self.first_of(self.graph.pools.len(), |element| element.pool);
        let stand = |(at, (pool, first)): (usize, (&Pool, Option<usize>))| {
            let scope = self.scope_of(pool.shape, first, |element| element.pool == Some(at));
            (!is_hidden(pool.shape)).then(|| self.stand(scope, None, None))
        };
        self.graph.pools.iter().zip(first).enumerate().map(stand).collect()
    }

    /// Where each lane stands; `lister` names the pool whose list holds it.
    pub(super) fn lanes(&self, is_hidden: &impl Fn(u32) -> bool, pools: &[Option<Stand>], lister: &[Option<usize>]) -> Vec<Option<Stand>> {
        let first = self.first_of(self.graph.lanes.len(), |element| element.lane);
        let stand = |(at, (lane, first)): (usize, (&Lane, Option<usize>))| {
            if is_hidden(lane.shape) {
                return None;
            }
            let list = lister.get(at).copied().flatten();
            if let Some(frame) = list.and_then(|pool| pools.get(pool).copied().flatten()) {
                return Some(Stand { pool: list, ..frame });
            }
            let scope = self.scope_of(lane.shape, first, |element| element.lane == Some(at));
            let pool = self.own.get(&lane.shape).copied().or(first).and_then(|at| self.graph.elements.get(at)?.pool);
            Some(self.stand(scope, pool, None).within(pools))
        };
        self.graph.lanes.iter().zip(first).enumerate().map(stand).collect()
    }

    pub(super) fn elements(&self, pools: &[Option<Stand>], lanes: &[Option<Stand>]) -> Vec<Option<Stand>> {
        let stand = |(element, in_file): (&Element, &bool)| {
            let of = self.home_of(element);
            in_file.then(|| self.stand(of.scope, of.pool, of.lane).within(pools).among(lanes))
        };
        self.graph.elements.iter().zip(&self.in_file).map(stand).collect()
    }

    /// Whether each pool holds an element that is no pool and no lane.
    pub(super) fn fills(&self) -> Vec<bool> {
        let mut fills = vec![false; self.graph.pools.len()];
        for element in
            self.graph.elements.iter().filter(|element| !matches!(element.kind, ElementKind::Pool | ElementKind::Lane | ElementKind::Unknown))
        {
            if let Some(fills) = self.home_of(element).pool.and_then(|pool| fills.get_mut(pool)) {
                *fills = true;
            }
        }
        fills
    }

    /// The element whose holders are those of `element` in the file: the activity that an intermediate event is attached to, else itself.
    fn home_of<'e>(&'e self, element: &'e Element) -> &'e Element {
        attached_to(element).filter(|at| self.in_file.get(*at) == Some(&true)).and_then(|at| self.graph.elements.get(at)).unwrap_or(element)
    }

    /// Where a thing stands whose nearest expanded sub-process, pool and lane in the drawing are these.
    fn stand(&self, scope: Option<usize>, pool: Option<usize>, lane: Option<usize>) -> Stand {
        let (mut inside, mut depth) = (None, 0_usize);
        let mut next = scope;
        // No sub-process holds itself, so that the walk upward ends before it has seen all.
        for _ in 0..self.graph.elements.len() {
            let Some(at) = next else { break };
            if self.holds.get(at) == Some(&true) {
                inside = inside.or(Some(at));
                depth = depth.saturating_add(1);
            }
            next = self.graph.elements.get(at).and_then(|element| element.scope);
        }
        Stand { inside, pool, lane, depth }
    }

    /// The nearest expanded sub-process that holds the pool or the lane `shape`: that of its own element, else, for a flowchart round BPMN elements, that of the first element in it, but for the
    /// sub-processes that stand in it too.
    fn scope_of(&self, shape: u32, first: Option<usize>, is_in: impl Fn(&Element) -> bool) -> Option<usize> {
        let element = |at: usize| self.graph.elements.get(at);
        if let Some(own) = self.own.get(&shape).copied().and_then(element) {
            return own.scope;
        }
        let mut scope = first.and_then(element)?.scope;
        for _ in 0..self.graph.elements.len() {
            let Some(held) = scope.and_then(element).filter(|sub_process| is_in(sub_process)) else { break };
            scope = held.scope;
        }
        scope
    }

    /// The first element that `of` puts in each of `count` things.
    fn first_of(&self, count: usize, of: impl Fn(&Element) -> Option<usize>) -> Vec<Option<usize>> {
        let mut first = vec![None; count];
        for (at, element) in self.graph.elements.iter().enumerate() {
            if let Some(first) = of(element).and_then(|thing| first.get_mut(thing)) {
                *first = first.or(Some(at));
            }
        }
        first
    }
}

/// Whether what is drawn in it is written in it: an expanded sub-process that is no call of a process that stands elsewhere, for a call activity holds nothing.
fn holds_shapes(kind: ElementKind) -> bool {
    matches!(kind, ElementKind::SubProcess { is_expanded: true, boundary, .. } if boundary != Boundary::Call)
}
