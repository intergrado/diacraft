//! The pages of a run: the one it starts from, and those that hold the content of its sub-processes. The walk goes by a list, and each page is read once.

use std::collections::HashMap;

use diacraft_doc::Document;

use super::takes::Links;
use crate::draw::Problem;
use crate::draw::subprocess::SubProcessLink;
use crate::error::shown;
use crate::solutions::process::graph::{Boundary, ElementKind, ProcessGraph};

/// How many pages of a ring are named.
const MOST_NAMES: usize = 8;

/// A page of a run.
#[derive(Debug)]
pub(super) struct Page {
    pub(super) graph: ProcessGraph,
    /// For each element whether an event, an activity or a gateway stands in it. One on its edge does not.
    pub(super) holds: Vec<bool>,
    /// For each element the page that is its content, by its place in the list of the pages.
    pub(super) content: Vec<Option<usize>>,
}

/// How far the search for a ring has come with a page.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    New,
    /// It is on the way that the search follows.
    OnWay,
    Done,
}

/// The page `page`, and after it every page that a sub-process of the pages before has its content on.
///
/// # Errors
/// There is no such page, one of them is too large, or some of them lead to each other in a ring.
pub(super) fn read(doc: &Document, page: u32, links: &mut Links<'_>) -> Result<Vec<Page>, Problem> {
    let mut wanted = vec![page];
    let mut places = HashMap::from([(page, 0)]);
    let mut pages: Vec<Page> = Vec::new();
    while let Some(next) = wanted.get(pages.len()).copied() {
        let graph = ProcessGraph::read(doc, next)?;
        links.learn(&graph);
        let holds = (0..graph.elements.len()).map(|at| links.holds_inside(&graph, at)).collect();
        let mut content = vec![None; graph.elements.len()];
        for (at, leads) in content.iter_mut().enumerate() {
            crate::tally::core::model_step();
            *leads = content_page(&graph, links, at).map(|page| {
                *places.entry(page).or_insert_with(|| {
                    wanted.push(page);
                    wanted.len() - 1
                })
            });
        }
        pages.push(Page { graph, holds, content });
    }
    // A page without an event, an activity or a gateway is nobody's content.
    let is_content: Vec<bool> = pages.iter().map(|page| links.holds_one(page.graph.page)).collect();
    for leads in pages.iter_mut().flat_map(|page| &mut page.content) {
        *leads = leads.filter(|at| is_content.get(*at).copied().unwrap_or(false));
    }
    match ring(&pages) {
        None => Ok(pages),
        Some(ring) => {
            let name = |at: &usize| pages.get(*at).and_then(|page| doc.page(page.graph.page)).map(|page| shown(&page.name)).unwrap_or_default();
            let names: Vec<String> = ring.iter().take(MOST_NAMES).map(name).collect();
            let names = joined(&names, ring.len());
            Err(Problem::failed(format!("{names} lead to each other.")))
        }
    }
}

/// The page that the element `at` of `graph` leads to as its content: that of a sub-process which holds nothing itself and calls no other.
fn content_page(graph: &ProcessGraph, links: &mut Links<'_>, at: usize) -> Option<u32> {
    let element = graph.elements.get(at)?;
    let ElementKind::SubProcess { boundary, for_compensation: false, .. } = element.kind else { return None };
    match element.subprocess {
        SubProcessLink::Page(page) if boundary != Boundary::Call && !links.holds_inside(graph, at) => Some(page),
        _ => None,
    }
}

/// The first pages that lead to each other in a ring, in its order, if there are any. Every page is led to from the first.
fn ring(pages: &[Page]) -> Option<Vec<usize>> {
    let leads: Vec<Vec<usize>> = pages.iter().map(|page| page.content.iter().flatten().copied().collect()).collect();
    let mut marks = vec![Mark::New; pages.len()];
    // The way to the page that is looked at, and how many of its leads each page of it has followed.
    let mut way = vec![(0_usize, 0_usize)];
    while let Some((at, followed)) = way.last_mut() {
        crate::tally::core::model_step();
        let (here, next) = (*at, leads.get(*at).and_then(|leads| leads.get(*followed)).copied());
        *followed += 1;
        if let Some(mark) = marks.get_mut(here) {
            *mark = if next.is_some() { Mark::OnWay } else { Mark::Done };
        }
        let Some(next) = next else {
            way.pop();
            continue;
        };
        match marks.get(next) {
            Some(Mark::New) => way.push((next, 0)),
            Some(Mark::OnWay) => return Some(way.iter().map(|(at, _)| *at).skip_while(|at| *at != next).collect()),
            Some(Mark::Done) | None => {}
        }
    }
    None
}

/// `names`, the first of `all`, as a list in a sentence: "Pay and Check", "A, B and C", "A, B and 7 others".
fn joined(names: &[String], all: usize) -> String {
    let more = all.saturating_sub(names.len());
    match names.split_last() {
        _ if more > 0 => format!("{} and {more} other{}", names.join(", "), if more == 1 { "" } else { "s" }),
        Some((last, [])) => last.clone(),
        Some((last, before)) => format!("{} and {last}", before.join(", ")),
        None => String::new(),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/pages/tests.rs"]
mod tests;
