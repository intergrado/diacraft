//! The table of the ids of a file, filled in one walk over its tree.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::El;

use crate::names::{Names, Space};

#[derive(Default)]
pub(super) struct Table<'a> {
    /// The local name of the first element of the model with each id.
    elements: HashMap<&'a str, &'a str>,
    /// The ids that a reference to a data object or a shape of a diagram names.
    shown: HashSet<&'a str>,
}

impl<'a> Table<'a> {
    /// The local name of the element called `id`.
    pub(super) fn element(&self, id: &str) -> Option<&'a str> {
        self.elements.get(id).copied()
    }

    /// Whether a shape of a diagram, or a reference that stands for a data object, names the element called `id`.
    pub(super) fn is_shown(&self, id: &str) -> bool {
        self.shown.contains(id)
    }

    /// Takes `el` and what is in it. What other programs keep has no element of the model. The tree is no deeper than the XML reader's limit.
    pub(super) fn take(&mut self, el: &'a El, names: &mut Names<'a>) {
        names.enter(el);
        let space = names.space(el);
        if space == Space::Model
            && let Some(id) = super::super::own_id(el)
        {
            self.elements.entry(id).or_insert_with(|| el.local());
        }
        let shows = match (space, el.local()) {
            (Space::Model, "dataObjectReference") => el.attr("dataObjectRef"),
            (Space::Diagram, "BPMNShape") => el.attr("bpmnElement"),
            _ => None,
        };
        self.shown.extend(shows.map(|shown| shown.trim().rsplit(':').next().unwrap_or_default()));
        if space != Space::Model || el.local() != "extensionElements" {
            el.elements().for_each(|child| self.take(child, names));
        }
        names.leave(el);
    }
}
