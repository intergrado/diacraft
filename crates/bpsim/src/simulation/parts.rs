//! What a read finds in a `BPSimData`: its scenarios, and what stands around them.

use super::{Data, Scenario};
use crate::tree::{Built, Node};

/// What a read finds: the data, its scenarios and what the limits count.
pub(crate) struct Parts {
    pub(crate) data: Data,
    pub(crate) scenarios: Vec<Scenario>,
    pub(crate) elements: usize,
    pub(crate) entries: usize,
}

impl Parts {
    /// The parts of what a pass over the data built.
    pub(crate) fn of(built: Built, hides_another: bool) -> Parts {
        let Built { mut data, elements, entries, mut own_bound } = built;
        let own_in_data = own_bound.pop().unwrap_or(false);
        let mut bound = own_bound.into_iter();
        let mut scenarios = Vec::new();
        let mut lead = Vec::new();
        for node in std::mem::take(&mut data.children) {
            match node {
                Node::Element(el) if el.is("Scenario") => {
                    scenarios.push(Scenario::new(std::mem::take(&mut lead), el, bound.next().unwrap_or(false)));
                }
                other => lead.push(other),
            }
        }
        Parts { data: Data { shell: data, trail: lead, own_bound: own_in_data, hides_another }, scenarios, elements, entries }
    }
}
