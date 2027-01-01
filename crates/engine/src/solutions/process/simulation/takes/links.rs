//! What the pages of a drawing say that decides which values their elements take, each page looked at once.

use std::collections::{HashMap, HashSet};

use diacraft_bpmn::model::LinkKind;
use diacraft_doc::Document;

use crate::solutions::process::graph::ProcessGraph;

/// The pages of a drawing, as far as they have been asked about.
pub(crate) struct Links<'a> {
    doc: &'a Document,
    pages: HashMap<u32, Facts>,
}

/// What one page says.
#[derive(Default)]
struct Facts {
    /// The elements that a sequence flow leads to.
    led_to: HashSet<usize>,
    /// The expanded sub-processes with a flow object standing in them.
    holding: HashSet<usize>,
    /// Whether the page holds a flow object.
    has_object: bool,
}

impl<'a> Links<'a> {
    pub(crate) fn new(doc: &'a Document) -> Links<'a> {
        Links { doc, pages: HashMap::new() }
    }

    /// Takes what the page of `graph` says, so that the page is not read again to ask about it.
    pub(in crate::solutions::process::simulation) fn learn(&mut self, graph: &ProcessGraph) {
        self.of(graph);
    }

    /// Whether a sequence flow leads to the element `element` of `graph`.
    pub(super) fn leads_to(&mut self, graph: &ProcessGraph, element: usize) -> bool {
        self.of(graph).led_to.contains(&element)
    }

    /// Whether a flow object stands in the element `element` of `graph`.
    pub(in crate::solutions::process::simulation) fn holds_inside(&mut self, graph: &ProcessGraph, element: usize) -> bool {
        self.of(graph).holding.contains(&element)
    }

    /// Whether the page `page` holds a flow object. A page too large to read holds many.
    pub(in crate::solutions::process::simulation) fn holds_one(&mut self, page: u32) -> bool {
        let doc = self.doc;
        let read = || {
            ProcessGraph::read(doc, page).map_or_else(|_| Facts { has_object: doc.page(page).is_some(), ..Facts::default() }, |graph| facts(&graph))
        };
        self.pages.entry(page).or_insert_with(read).has_object
    }

    /// What the page of `graph` says.
    fn of(&mut self, graph: &ProcessGraph) -> &Facts {
        self.pages.entry(graph.page).or_insert_with(|| facts(graph))
    }
}

/// What the page of `graph` says, in one pass over its elements and one over its flows.
fn facts(graph: &ProcessGraph) -> Facts {
    let led_to = graph.flows.iter().filter(|flow| matches!(flow.kind, LinkKind::Sequence(_))).filter_map(|flow| flow.to?.element).collect();
    let mut found = Facts { led_to, ..Facts::default() };
    for element in graph.elements.iter().filter(|element| element.kind.is_flow_object()) {
        found.has_object = true;
        // An event on the edge of a sub-process does not stand in it.
        if let Some(scope) = element.scope.filter(|scope| element.attached_to != Some(*scope)) {
            found.holding.insert(scope);
        }
    }
    found
}
