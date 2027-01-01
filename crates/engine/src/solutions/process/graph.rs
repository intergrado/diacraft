//! A BPMN page as a process: its elements, its flows, its pools and lanes, and where each stands. The reader decides nothing: it says what the page holds, odd things too,
//! and each user of it decides.

mod connector;
mod element;
mod glue;
mod holding;
mod kind;
mod may_hold;
mod name;
mod odd_kinds;
mod order;
mod place;
mod pools;
mod rows;
mod walk;

pub(crate) use connector::{CONNECTING_TYPE, Connector, Reached};
pub(crate) use element::Element;
pub(crate) use kind::{Boundary, ElementKind};
pub(crate) use may_hold::MayHold;
pub(crate) use name::{lines_cost, shown_lines, text_cost};
pub(crate) use odd_kinds::OddKinds;
pub(crate) use place::Side;
pub(crate) use pools::{Lane, Pool};

use std::collections::HashMap;

use diacraft_bpmn::model::LinkKind;
use diacraft_doc::{Document, ShapeRef, SheetRef};

use rows::Rows;
use walk::Found;

use crate::draw::subprocess::SubProcessLinks;
use crate::draw::{Problem, Reader};

/// What a page holds as a process. Everything is in the order of the page: the stacking order, a group's members after the group.
#[derive(Clone, Debug, Default)]
pub(crate) struct ProcessGraph {
    /// The `ID` of the page.
    pub(crate) page: u32,
    pub(crate) elements: Vec<Element>,
    pub(crate) flows: Vec<Connector>,
    /// The frames that hold an element, or are one.
    pub(crate) pools: Vec<Pool>,
    /// The lanes of the pools, and those with an element in them that no pool lists.
    pub(crate) lanes: Vec<Lane>,
    /// How many connectors are plain lines: they say no kind of flow.
    pub(crate) plain_lines: usize,
    /// For each element the flows that leave it, in [`ProcessGraph::flows`].
    leaving: Vec<Vec<usize>>,
    /// For each event whose handle is glued to an activity that takes events, that activity.
    glued: HashMap<usize, usize>,
}

impl ProcessGraph {
    /// Reads the page `page` of `doc`: one walk of its shapes and one pass over its `Connect` rows, of which the first 200,000 count, then the links of the page and of
    /// the pages they name, each once. A page with more elements or flows than a BPMN file may have is refused in words.
    pub(crate) fn read(doc: &Document, page: u32) -> Result<ProcessGraph, Problem> {
        let mut graph = ProcessGraph::without_links(&Reader::new(doc), page)?;
        let mut links = SubProcessLinks::states_only(doc);
        for element in graph.elements.iter_mut().filter(|element| !element.is_member) {
            element.subprocess = links.state(page, element.shape);
        }
        Ok(graph)
    }

    /// [`ProcessGraph::read`] of this page alone, for a caller that asks no sub-process where it leads: each leads nowhere.
    pub(crate) fn without_links(reader: &Reader<'_>, page: u32) -> Result<ProcessGraph, Problem> {
        let on = reader.doc().page(page).ok_or_else(|| Problem::bad(format!("There is no page {page}.")))?;
        let Found { mut graph, at, glue } = Found::on(reader, on)?;
        graph.page = page;
        for flow in &mut graph.flows {
            [flow.from, flow.to] = glue.ends_of(flow.shape);
        }
        graph.glued = place::glued(reader, &graph.elements, &at, &glue);
        let pools = place::stand(reader, page, &mut graph.elements, &at, &graph.glued)?;
        (graph.pools, graph.lanes) = (pools.pools, pools.lanes);
        graph.leaving = graph.flows_from_each();
        Ok(graph)
    }

    /// The flows that leave the element, in the order of the page, in [`ProcessGraph::flows`].
    pub(crate) fn outgoing(&self, element: usize) -> &[usize] {
        self.leaving.get(element).map_or(&[], Vec::as_slice)
    }

    /// For each element the flows whose begin is at it.
    fn flows_from_each(&self) -> Vec<Vec<usize>> {
        by_begin(self.elements.len(), self.flows.iter().map(|flow| flow.from?.element))
    }
}

/// Whether the shape at `at` is a BPMN element.
pub(crate) fn is_element(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    ElementKind::read(&Rows::new(reader, &SheetRef::Shape(at.clone()))).is_some()
}

/// Whether the shape at `at` says that it is a flow: the category and the kind that the flow masters have.
pub(crate) fn is_flow(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let rows = Rows::new(reader, &sheet);
    connector::kind_of(&rows).is_some() && rows.categories().iter().any(|category| category.eq_ignore_ascii_case("Connecting Object"))
}

/// The kind that the connector at `at` says it is as a flow; `None` for a plain line, which says none, and for one whose row holds a word that is no kind.
pub(crate) fn flow_kind(reader: &Reader<'_>, at: &ShapeRef) -> Option<LinkKind> {
    let sheet = SheetRef::Shape(at.clone());
    let rows = Rows::new(reader, &sheet);
    connector::kind_of(&rows).filter(|_| !rows.is_odd::<LinkKind>(CONNECTING_TYPE))
}

/// The name of the activity at `at`, as the graph of its page gives it; `None` for a shape that is no activity.
pub(crate) fn activity_name(reader: &Reader<'_>, at: &ShapeRef) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let rows = Rows::new(reader, &sheet);
    ElementKind::read(&rows).filter(|kind| kind.is_activity()).map(|_| name::name_of(reader, at, &rows))
}

/// For each of `elements` elements the places of the flows that begin at it, in their order. `begins` says of each flow at which element it begins.
fn by_begin(elements: usize, begins: impl Iterator<Item = Option<usize>>) -> Vec<Vec<usize>> {
    let mut leaving = vec![Vec::new(); elements];
    for (place, begin) in begins.enumerate() {
        if let Some(flows) = begin.and_then(|element| leaving.get_mut(element)) {
            flows.push(place);
        }
    }
    leaving
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/graph/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/solutions/process/graph/kani_proofs.rs"]
mod kani_proofs;
