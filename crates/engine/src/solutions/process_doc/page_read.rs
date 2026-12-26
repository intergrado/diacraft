//! A page as a report reads it: its process, where its shapes stand, which of them are hidden, and which have a section of the report.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Page, ShapeRef, SheetRef};
use diacraft_report::{Anchor, Link, Run};

use super::hidden::Hidden;
use super::options::Settled;
use super::tree::{Chapter, Rules, chapters, is_among};
use super::words::{Label, Words, kind};
use crate::draw::{Problem, Reader, find_named};
use crate::solutions::process::graph::{ProcessGraph, Reached};
use crate::webpage::shape_name;

/// A page as a report reads it.
pub(super) struct PageRead<'d> {
    pub(super) page: &'d Page,
    pub(super) graph: ProcessGraph,
    pub(super) hidden: Hidden,
    /// The chapters of the page; none before [`PageRead::tell`].
    pub(super) chapters: Vec<Chapter>,
    /// The sections of the report that tell a shape of this page, by the shape's `ID`; none for a page that is not told.
    pub(super) sections: HashMap<u32, Section>,
    /// Where each element, flow, pool and lane is, and each shape at the end of a flow.
    at: HashMap<u32, ShapeRef>,
    /// Which of them are hidden.
    unseen: HashSet<u32>,
}

/// A section of the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Section {
    pub(super) anchor: Anchor,
    pub(super) heading: String,
}

impl<'d> PageRead<'d> {
    pub(super) fn new(reader: &Reader<'d>, page: &'d Page) -> Result<PageRead<'d>, Problem> {
        let graph = ProcessGraph::read(reader.doc(), page.id)?;
        let at = find_named(reader.doc(), page.id, &shapes_of(&graph))?;
        let hidden = Hidden::on(reader, page.id);
        let unseen = at.iter().filter(|(id, at)| hidden.holds(reader, **id, at)).map(|(id, _)| *id).collect();
        Ok(PageRead { page, graph, hidden, chapters: Vec::new(), sections: HashMap::new(), at, unseen })
    }

    /// Whether the page is a BPMN page: it holds a BPMN element.
    pub(super) fn is_bpmn(&self) -> bool {
        !self.graph.elements.is_empty()
    }

    /// Works out what of the page is told as `choices` say, and where.
    pub(super) fn tell(&mut self, choices: &Settled, words: &Words) {
        let is_told =
            |element: usize| self.graph.elements.get(element).is_some_and(|of| is_among(choices.kinds, of.kind) && !self.unseen.contains(&of.shape));
        let is_pool_told = |pool: usize| self.graph.pools.get(pool).is_some_and(|pool| !self.unseen.contains(&pool.shape));
        let heading = |element: usize| self.heading(words, element);
        let rules = Rules { order: choices.order, heading: &heading, is_told: &is_told, is_pool_told: &is_pool_told };
        let chapters = chapters(&self.graph, &rules);
        let mut sections = HashMap::new();
        for chapter in &chapters {
            if let Some(pool) = chapter.pool.and_then(|pool| self.graph.pools.get(pool)) {
                let heading = if pool.name.is_empty() { words.of(Label::Pool) } else { &pool.name };
                sections.insert(pool.shape, Section { anchor: Anchor::new("pool", &[self.page.id, pool.shape]), heading: heading.to_owned() });
            }
            for told in &chapter.elements {
                let Some(of) = self.graph.elements.get(told.element) else { continue };
                let anchor = Anchor::new("element", &[self.page.id, of.shape]);
                sections.insert(of.shape, Section { anchor, heading: self.heading(words, told.element) });
            }
        }
        (self.chapters, self.sections) = (chapters, sections);
    }

    /// The heading of an element: its name, or its kind when it has none.
    pub(super) fn heading(&self, words: &Words, element: usize) -> String {
        self.graph.elements.get(element).map_or_else(String::new, |of| if of.name.is_empty() { kind(words, of.kind) } else { of.name.clone() })
    }

    /// The name of what the end of a flow is at, a link when the report has a section for it.
    pub(super) fn named(&self, reader: &Reader<'_>, words: &Words, end: Reached) -> Run {
        let element = end.element.and_then(|element| Some((self.graph.elements.get(element)?.shape, self.heading(words, element))));
        let (shape, name) = element.unwrap_or_else(|| (end.shape, self.name_of_other(reader, end.shape)));
        Run { link: self.link_to(shape), ..Run::plain(name) }
    }

    /// An element's name, a link when the report has a section for it.
    pub(super) fn named_element(&self, words: &Words, element: usize) -> Run {
        let shape = self.graph.elements.get(element).map(|of| of.shape);
        Run { link: shape.and_then(|shape| self.link_to(shape)), ..Run::plain(self.heading(words, element)) }
    }

    /// The sheet of an element, a flow, a pool or a lane.
    pub(super) fn sheet(&self, shape: u32) -> Option<SheetRef> {
        self.at.get(&shape).cloned().map(SheetRef::Shape)
    }

    /// Where an element, a flow, a pool or a lane is.
    pub(super) fn place(&self, shape: u32) -> Option<&ShapeRef> {
        self.at.get(&shape)
    }

    /// Whether an element, a flow, a pool or a lane is hidden, or left out by a print.
    pub(super) fn is_hidden(&self, shape: u32) -> bool {
        self.unseen.contains(&shape)
    }

    fn link_to(&self, shape: u32) -> Option<Link> {
        self.sections.get(&shape).map(|section| Link::anchor(section.anchor.clone()))
    }

    /// The name of a shape that is no BPMN element: a frame of a flowchart round some is told by the text it shows.
    fn name_of_other(&self, reader: &Reader<'_>, shape: u32) -> String {
        if let Some(pool) = self.graph.pools.iter().find(|pool| pool.shape == shape && !pool.name.is_empty()) {
            return pool.name.clone();
        }
        let of = self.at.get(&shape).and_then(|at| Some((at, reader.resolver().shape(at)?)));
        of.map_or_else(String::new, |(at, shape)| shape_name(reader.resolver(), at, shape))
    }
}

/// The anchor of a page's chapter.
pub(super) fn page_anchor(page: u32) -> Anchor {
    Anchor::new("page", &[page])
}

/// The `ID`s of what the graph names.
fn shapes_of(graph: &ProcessGraph) -> HashSet<u32> {
    let elements = graph.elements.iter().map(|element| element.shape);
    let flows = graph.flows.iter().flat_map(|flow| [Some(flow.shape), flow.from.map(|end| end.shape), flow.to.map(|end| end.shape)]).flatten();
    let frames = graph.pools.iter().map(|pool| pool.shape).chain(graph.lanes.iter().map(|lane| lane.shape));
    elements.chain(flows).chain(frames).collect()
}
