//! Which elements of a page are told, in what order and how deep: the chapters of a page.

use std::collections::HashMap;

use super::options::{Kinds, Order};
use crate::solutions::process::graph::{ElementKind, ProcessGraph};

/// The elements of a pool, or those that no pool told holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Chapter {
    /// The pool, in the graph's pools.
    pub(super) pool: Option<usize>,
    pub(super) elements: Vec<Told>,
}

/// An element that is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Told {
    /// Its place in the graph's elements.
    pub(super) element: usize,
    /// How many sub-processes that are told hold it.
    pub(super) depth: usize,
}

/// What the choices and the page say of what is told.
pub(super) struct Rules<'a> {
    pub(super) order: Order,
    /// The heading of an element, by which [`Order::Name`] sorts.
    pub(super) heading: &'a dyn Fn(usize) -> String,
    pub(super) is_told: &'a dyn Fn(usize) -> bool,
    pub(super) is_pool_told: &'a dyn Fn(usize) -> bool,
}

/// Where elements that are told together stand: right inside a sub-process, or in a pool and in no sub-process.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Group {
    Scope(usize),
    Pool(Option<usize>),
}

/// The chapters of the page `graph`: a pool each, in the order they were added, and last the elements no pool holds, when any is told.
pub(super) fn chapters(graph: &ProcessGraph, rules: &Rules<'_>) -> Vec<Chapter> {
    let mut groups: HashMap<Group, Vec<usize>> = HashMap::new();
    let mut put = |element: usize, holder: Option<usize>| {
        let pool = || graph.elements.get(element).and_then(|of| of.pool).filter(|pool| (rules.is_pool_told)(*pool));
        groups.entry(holder.map_or_else(|| Group::Pool(pool()), Group::Scope)).or_default().push(element);
    };
    // Every group takes the elements in the order of these two lists, the flow objects first.
    let mut flow_objects = graph.in_flow_order();
    if rules.order != Order::Flow {
        sort(graph, rules, &mut flow_objects);
    }
    for element in flow_objects {
        put(element, graph.told_in(element));
    }
    let is_data = |kind: ElementKind| matches!(kind, ElementKind::Data | ElementKind::Store | ElementKind::Message);
    let mut data: Vec<usize> = graph.elements.iter().enumerate().filter(|(_, of)| is_data(of.kind)).map(|(element, _)| element).collect();
    sort(graph, rules, &mut data);
    for element in data {
        put(element, graph.elements.get(element).and_then(|of| of.scope));
    }
    let mut pools: Vec<usize> = (0..graph.pools.len()).filter(|pool| (rules.is_pool_told)(*pool)).collect();
    pools.sort_by_key(|pool| graph.pools.get(*pool).map(|pool| pool.shape));
    let told = pools.into_iter().map(Some).chain([None]).map(|pool| Chapter { pool, elements: walk(&mut groups, Group::Pool(pool), rules.is_told) });
    told.filter(|chapter| chapter.pool.is_some() || !chapter.elements.is_empty()).collect()
}

/// Whether `kinds` has elements of the kind `kind`.
pub(super) fn is_among(kinds: Kinds, kind: ElementKind) -> bool {
    match kind {
        ElementKind::Task { .. } | ElementKind::SubProcess { .. } => kinds.activities,
        ElementKind::Gateway { .. } => kinds.gateways,
        ElementKind::Event { .. } => kinds.events,
        ElementKind::Data | ElementKind::Store | ElementKind::Message => kinds.data,
        ElementKind::Annotation | ElementKind::Group | ElementKind::Pool | ElementKind::Lane | ElementKind::Unknown => false,
    }
}

/// Sorts `elements` by name or by when they were added; equal names stand in the order they were added.
fn sort(graph: &ProcessGraph, rules: &Rules<'_>, elements: &mut [usize]) {
    let added = |element: usize| graph.elements.get(element).map(|of| of.shape);
    match rules.order {
        Order::Name => elements.sort_by_cached_key(|element| ((rules.heading)(*element).to_lowercase(), added(*element))),
        Order::Flow | Order::Drawing => elements.sort_by_key(|element| added(*element)),
    }
}

/// The elements told of the group `from` and of what is inside them, each before what is inside it. What is inside one that is not told stands in its place, at its level.
fn walk(groups: &mut HashMap<Group, Vec<usize>>, from: Group, is_told: &dyn Fn(usize) -> bool) -> Vec<Told> {
    let mut told = Vec::new();
    // What is still to be looked at, the next one last.
    let mut left: Vec<Told> = Vec::new();
    let mut enter = |left: &mut Vec<Told>, group: Group, depth: usize| {
        let inside = groups.remove(&group).unwrap_or_default();
        left.extend(inside.into_iter().rev().map(|element| Told { element, depth }));
    };
    enter(&mut left, from, 0);
    while let Some(next) = left.pop() {
        let is_told = is_told(next.element);
        if is_told {
            told.push(next);
        }
        enter(&mut left, Group::Scope(next.element), next.depth.saturating_add(usize::from(is_told)));
    }
    told
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process_doc/tree/tests.rs"]
mod tests;
