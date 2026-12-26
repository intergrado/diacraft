//! The resources of a file by the names that a selection has for them.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_bpmn::model::Resource;
use diacraft_bpmn::{Named, Simulation};
use diacraft_bpsim::Selection;
use diacraft_container::xml::El;

/// The element of BPSim that holds a selection.
const EXPRESSION: &str = "ExpressionParameter";

/// The resources of a file, by their places in its list.
#[derive(Default)]
pub(super) struct Resources {
    by_id: HashMap<Arc<str>, usize>,
    /// `None` for a name that several have.
    by_name: HashMap<Arc<str>, Option<usize>>,
    /// Those that the simulation names.
    named: BTreeSet<usize>,
}

impl Resources {
    /// Those of a file with the simulation data `read`.
    pub(super) fn of(read: &Simulation, resources: &[Resource]) -> Resources {
        let mut found = Resources::default();
        for (place, (resource, id)) in resources.iter().zip(&read.resources).enumerate() {
            if !id.is_empty() {
                found.by_id.entry(Arc::clone(id)).or_insert(place);
            }
            found.by_name.entry(Arc::clone(&resource.name)).and_modify(|only| *only = None).or_insert(Some(place));
        }
        found.named = read.names.values().filter_map(named).collect();
        for data in &read.data {
            found.take_selected(data);
        }
        found
    }

    /// The resource that `name` in a selection means: the one with that id, else the only one with that name.
    pub(super) fn find(&self, name: &str) -> Option<usize> {
        self.by_id.get(name).copied().or_else(|| self.by_name.get(name).copied().flatten())
    }

    /// Whether the simulation names the resource at `place`: with an entry for it or for a role that refers to it, or in a selection.
    pub(super) fn is_named(&self, place: usize) -> bool {
        self.named.contains(&place)
    }

    /// Notes those that the selections in `data` name. The elements that are open stand in a list, so the depth of the data is no depth of calls.
    fn take_selected(&mut self, data: &El) {
        let mut open = vec![data];
        while let Some(el) = open.pop() {
            if el.is(EXPRESSION)
                && let Some(selection) = el.attr("value").and_then(Selection::read)
            {
                let places: Vec<usize> = selection.choices.iter().filter_map(|choice| self.find(&choice.name)).collect();
                self.named.extend(places);
            }
            open.extend(el.elements());
        }
    }
}

/// The resource that an entry of the simulation is for.
fn named(named: &Named) -> Option<usize> {
    match named {
        Named::Resource(place) => Some(*place),
        Named::Role { resource, .. } => *resource,
        Named::Node(_) | Named::Flow(_) | Named::Process(_) => None,
    }
}
