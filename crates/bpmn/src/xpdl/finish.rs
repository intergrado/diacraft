//! What is left to do once the places are known: the lanes of the steps, and what is told only of what is drawn.

use super::front::{Front, Told};
use super::places;
use crate::error::Error;
use crate::notes::{case, class, xpdl_class};
use crate::raw::{Origin, Owner, Raw, RawDiagram, Ref, Sort};

impl<'a> Front<'a> {
    /// The lists of the package, with its pages.
    pub(super) fn into_raw(mut self) -> Result<Raw<'a>, Error> {
        let diagrams = places::pages(&mut self.raw, &self.given)?;
        Ok(self.finished(diagrams))
    }

    /// The lists of the package, whose pages are `diagrams`. With none it is laid out as one page.
    fn finished(mut self, diagrams: Vec<RawDiagram<'a>>) -> Raw<'a> {
        self.tell_ends();
        self.close(&diagrams);
        self.fill_lanes();
        for (told, class) in std::mem::take(&mut self.waiting.told) {
            let found = match told {
                Told::Node(at) => self.raw.nodes.get(at).map(|node| (node.id, node.is_left_out)),
                Told::Flow(at) => self.raw.flows.get(at).map(|flow| (flow.id, flow.is_left_out)),
            };
            if let Some((id, false)) = found {
                self.raw.notes.add(class, id);
            }
        }
        if self.is_empty() {
            self.raw.notes.count(xpdl_class::NOTHING_TO_DRAW, 1);
        }
        self.raw.diagrams = diagrams;
        self.raw
    }

    /// Counts the connectors that still have an end without an element, and leaves them out: a transition for each such end, any other once.
    fn tell_ends(&mut self) {
        for flow in self.raw.flows.iter_mut().filter(|flow| !flow.is_left_out) {
            let ends = [flow.sources.first().copied(), flow.target].into_iter().flatten();
            let mut lost: Vec<&str> = ends.filter(|end| end.found.is_none()).map(|end| end.attribute).collect();
            if !matches!(flow.sort, Sort::Sequence(_)) {
                lost.truncate(1);
            }
            flow.is_left_out = !lost.is_empty();
            for attribute in lost {
                self.raw.notes.add(class::REFERENCE_UNRESOLVED, &case(flow.id, attribute));
            }
        }
    }

    /// Puts each shape in the lane it names. One that names a lane of a pool that shows another process stands there.
    fn fill_lanes(&mut self) {
        for (at, (node, given)) in self.raw.nodes.iter_mut().zip(&self.given.nodes).enumerate().filter(|(_, (_, given))| given.set.is_none()) {
            let named = given.entries.iter().find_map(|entry| self.given.lanes.get(entry.lane?)?.drawn);
            let Some(lane) = named.and_then(|lane| self.raw.lanes.get_mut(lane)).filter(|lane| !lane.is_left_out) else { continue };
            lane.members.push(Ref { id: None, found: Some(Owner::Node(at)), attribute: "LaneId" });
            node.inside.process = Some(lane.process);
        }
    }

    /// Whether the package holds no pool with a frame, no step and nothing else that is drawn.
    fn is_empty(&self) -> bool {
        self.raw.participants.iter().all(|pool| pool.is_left_out) && self.raw.nodes.iter().all(|node| node.origin == Origin::DataStore)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/xpdl/finish/tests.rs"]
mod tests;
