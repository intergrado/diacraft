//! One page as a process, and what of it the rules look at.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Owner, Page, ShapeRef};

use super::Compared;
use crate::draw::{Problem, Reader};
use crate::solutions::process::graph::{Connector, Element, ProcessGraph};

/// A page as a process. **A shape inside a group is no target of a rule**, so the elements and the flows it gives are those that stand on the page itself. Of the shapes of an
/// `ID` that a hostile page repeats, the first counts.
pub(super) struct PageRead {
    pub(super) graph: ProcessGraph,
    /// The place of each shape in the page's own list, by its `ID`.
    places: HashMap<u32, u32>,
}

/// A process, by its place in the lists of the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Process {
    /// A sub-process.
    Nested(usize),
    Pool(usize),
    /// What stands in neither.
    Page,
}

impl PageRead {
    pub(super) fn read(reader: &Reader<'_>, page: &Page) -> Result<PageRead, Problem> {
        let graph = ProcessGraph::without_links(reader, page.id)?;
        let mut places = HashMap::with_capacity(page.shapes.len());
        for (place, shape) in (0_u32..).zip(page.shapes.iter()).filter(|(_, shape)| !shape.del) {
            places.entry(shape.id).or_insert(place);
        }
        Ok(PageRead { graph, places })
    }

    /// Where the shape `id` is, when it stands on the page itself.
    pub(super) fn shape_ref(&self, id: u32) -> Option<ShapeRef> {
        self.places.get(&id).map(|place| ShapeRef::top(Owner::Page(self.graph.page), *place))
    }

    /// The elements, each with its place in the graph.
    pub(super) fn elements(&self) -> impl Iterator<Item = (usize, &Element)> {
        let mut seen = HashSet::new();
        self.graph.elements.iter().enumerate().filter(move |(_, element)| !element.is_member && seen.insert(element.shape))
    }

    pub(super) fn flows(&self) -> impl Iterator<Item = &Connector> {
        let mut seen = HashSet::new();
        self.graph.flows.iter().filter(move |flow| self.places.contains_key(&flow.shape) && seen.insert(flow.shape))
    }

    /// What a rule found that looked at `looked_at` things and raises an issue on each of `shapes`.
    pub(super) fn compared(&self, shapes: impl IntoIterator<Item = u32>, looked_at: usize) -> Compared {
        let mut shapes: Vec<u32> = shapes.into_iter().collect();
        shapes.sort_unstable_by_key(|id| (self.places.get(id), *id));
        shapes.dedup();
        Compared { at: shapes.into_iter().map(Some).collect(), looked_at, ..Compared::default() }
    }

    /// What a rule about doubled things found that looked at `looked_at` things: an issue on each shape of each of `groups`, which the answer keeps.
    pub(super) fn grouped(&self, groups: Vec<Vec<u32>>, looked_at: usize) -> Compared {
        let compared = self.compared(groups.iter().flatten().copied(), looked_at);
        Compared { groups, ..compared }
    }
}

/// The process that `element` is in: the nearest expanded sub-process that holds it, one on whose edge it stands included, else its pool, else the page.
pub(super) fn process_of(element: &Element) -> Process {
    element.scope.map(Process::Nested).or(element.pool.map(Process::Pool)).unwrap_or(Process::Page)
}
