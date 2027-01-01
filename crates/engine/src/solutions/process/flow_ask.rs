//! Whether BPMN allows what a person is drawing, asked while it is drawn: the words of the refusal, and nothing changes. The rules are those the commands refuse by
//! (`flow_gate`).

use std::cell::OnceCell;

use diacraft_doc::{Document, SheetRef};

use super::flow_gate;
use super::graph::{ElementKind, ProcessGraph};
use super::may_join::{Fresh, Joined, Refusal};
use crate::draw::{Reader, Which, require_shape};
use crate::snap::{DropMaster, drop_copy};

/// The questions of one drag of a connector's end, or of one strip of shapes, on one page. The page is read as a process at the first question that needs it and kept, so the drawing must
/// stay as it was while this lives.
#[derive(Clone, Debug)]
pub struct FlowAsk {
    page: u32,
    /// Empty until a question needs the page; `None` in it for a page that is not tested.
    graph: OnceCell<Option<ProcessGraph>>,
}

impl FlowAsk {
    /// The questions about the page `page`.
    #[must_use]
    pub fn on(page: u32) -> FlowAsk {
        FlowAsk { page, graph: OnceCell::new() }
    }

    /// Whether a question has read the page.
    #[must_use]
    pub fn has_read(&self) -> bool {
        self.graph.get().is_some()
    }

    /// Whether a new connector between the shapes `ends`, its begin first and `None` for a loose one, is a question at all: its ends are BPMN elements, or loose on a page of BPMN.
    #[must_use]
    pub fn concerns(&self, doc: &Document, ends: [Option<u32>; 2]) -> bool {
        flow_gate::may_be_a_flow(doc, self.page, ends).unwrap_or(false)
    }

    /// Whether moving the end `which` of the connector `id` onto the shape `target` is a question at all.
    #[must_use]
    pub fn concerns_end(&self, doc: &Document, id: u32, which: Which, target: u32) -> bool {
        flow_gate::is_asked_of_end(doc, self.page, id, which, target).unwrap_or(false)
    }

    /// The words that BPMN refuses a new connector between `ends` with; `None` where it is allowed, and where nothing is asked.
    #[must_use]
    pub fn new_flow(&self, doc: &Document, ends: [Option<u32>; 2]) -> Option<&'static str> {
        if !self.concerns(doc, ends) {
            return None;
        }
        words(flow_gate::refused_new(self.graph(doc)?, doc, self.page, ends).ok().flatten())
    }

    /// The words that BPMN refuses the end `which` of the flow `id` on the shape `target` with; `None` where it is allowed, and where nothing is asked.
    #[must_use]
    pub fn moved_end(&self, doc: &Document, id: u32, which: Which, target: u32) -> Option<&'static str> {
        if !self.concerns_end(doc, id, which, target) {
            return None;
        }
        words(flow_gate::refused_end(self.graph(doc)?, doc, self.page, id, which, target).ok().flatten())
    }

    /// The words that BPMN refuses the flow with that AutoConnect would draw from the shape `from` to a shape dropped of `master` beside it; `None` where it is allowed, and
    /// where nothing is asked. The shape is made of the master on a copy of the drawing whose page holds no shapes, and stands where the flow from `from` leads.
    #[must_use]
    pub fn new_shape(&self, doc: &Document, from: u32, master: DropMaster<'_>) -> Option<&'static str> {
        if !self.concerns(doc, [Some(from), None]) {
            return None;
        }
        let (copy, made) = drop_copy(doc, self.page, master, (0.0, 0.0), None)?;
        let made = require_shape(&copy, self.page, made).ok()?;
        let kind = ElementKind::of(&Reader::new(&copy), &SheetRef::Shape(made))?;
        let graph = self.graph(doc)?;
        let Ok(Joined::Element(source)) = Joined::of_shape(graph, doc, self.page, from) else { return None };
        let made = Joined::Fresh(Fresh::beside(graph, source, kind));
        words(flow_gate::refused_pair(graph, Joined::Element(source), made))
    }

    /// The page as a process, read at the first call.
    fn graph(&self, doc: &Document) -> Option<&ProcessGraph> {
        self.graph.get_or_init(|| ProcessGraph::read(doc, self.page).ok()).as_ref()
    }
}

/// The words a person reads for `refusal`.
fn words(refusal: Option<Refusal>) -> Option<&'static str> {
    refusal.map(|refusal| refusal.reason.words())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/flow_ask/tests.rs"]
mod tests;
