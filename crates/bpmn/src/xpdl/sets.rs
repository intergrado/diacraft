//! The sets of steps: how deep the blocks open them in one another, and what is left out with those that stay closed.

use std::collections::{HashMap, HashSet, VecDeque};

use super::front::Front;
use crate::error::Error;
use crate::limits::MAX_SUB_PROCESS_DEPTH;
use crate::notes::class;
use crate::raw::{Owner, RawDiagram};

impl Front<'_> {
    /// Refuses sets that blocks open one from the next deeper than the limit, and counts those that nothing drawn leads to. Each set is visited once, so a circle ends at its first repeat.
    pub(super) fn check_nesting(&mut self) -> Result<(), Error> {
        let mut named = vec![false; self.given.sets.len()];
        let mut roots = VecDeque::new();
        for node in &self.given.nodes {
            let Some(set) = node.opens else { continue };
            if let Some(named) = named.get_mut(set) {
                *named = true;
            }
            if node.set.is_none() {
                roots.push_back((set, 1));
            }
        }
        let mut seen = vec![false; self.given.sets.len()];
        self.visit(roots, &mut seen)?;
        // What is left is named by no block, or only by one that is in such a set or in a circle.
        let unnamed = (0..named.len()).filter(|set| named.get(*set) == Some(&false));
        for set in unnamed.chain(0..named.len()) {
            if seen.get(set) == Some(&false) {
                let id = self.given.sets.get(set).map_or("", |set| set.id);
                self.raw.notes.add(class::NOT_DEPICTED, id);
                self.visit(VecDeque::from([(set, 1)]), &mut seen)?;
            }
        }
        Ok(())
    }

    /// Marks the sets `next`, each with its depth, and those their blocks open.
    fn visit(&mut self, mut next: VecDeque<(usize, usize)>, seen: &mut [bool]) -> Result<(), Error> {
        while let Some((at, depth)) = next.pop_front() {
            self.steps = self.steps.saturating_add(1);
            let (Some(set), Some(seen)) = (self.given.sets.get(at), seen.get_mut(at)) else { continue };
            if std::mem::replace(seen, true) {
                continue;
            }
            if depth > MAX_SUB_PROCESS_DEPTH {
                return Err(Error::too_large(format!("sub-processes are nested more than {MAX_SUB_PROCESS_DEPTH} levels deep")));
            }
            let opened = set.nodes.iter().filter_map(|node| self.given.nodes.get(*node)?.opens);
            next.extend(opened.map(|set| (set, depth.saturating_add(1))));
        }
        Ok(())
    }

    /// Leaves out what is in the sets that no shape of `diagrams` opens, puts what is in the others in the block that opens them, and counts each drawn block that is closed over something.
    pub(super) fn close(&mut self, diagrams: &[RawDiagram<'_>]) {
        let mut drawn = HashSet::new();
        let mut opened: HashMap<usize, usize> = HashMap::new();
        for shape in diagrams.iter().flat_map(|diagram| &diagram.shapes) {
            let Some(Owner::Node(at)) = shape.of.as_ref().and_then(|of| of.found) else { continue };
            drawn.insert(at);
            if shape.is_expanded
                && let Some(set) = self.given.nodes.get(at).and_then(|node| node.opens)
            {
                opened.insert(set, at);
                drawn.remove(&at);
            }
        }
        let is_closed = |set: Option<usize>| set.is_some_and(|set| !opened.contains_key(&set));
        for (at, (node, given)) in self.raw.nodes.iter_mut().zip(&self.given.nodes).enumerate() {
            node.is_left_out |= is_closed(given.set);
            node.inside.parent = given.set.and_then(|set| opened.get(&set)).copied();
            // A file without places is one page of all that is in no set.
            let is_drawn = if diagrams.is_empty() { !node.is_left_out } else { drawn.contains(&at) };
            let holds_something = given.opens.and_then(|set| self.given.sets.get(set)).is_some_and(|set| !set.nodes.is_empty());
            if is_drawn && holds_something {
                self.raw.notes.add(class::SUBPROCESS_CONTENT_HIDDEN, node.id);
            }
        }
        // A flow of one process may end on a step of another that no shape shows: it is left out with that step.
        let is_in_closed_set_of_another = |process: Option<usize>, end: Option<Owner>| {
            let Some(Owner::Node(at)) = end else { return false };
            let is_another = self.raw.nodes.get(at).is_some_and(|node| node.inside.process != process);
            is_another && self.given.nodes.get(at).is_some_and(|node| is_closed(node.set))
        };
        for (flow, given) in self.raw.flows.iter_mut().zip(&self.given.flows) {
            let ends = [flow.sources.first().and_then(|end| end.found), flow.target.and_then(|end| end.found)];
            flow.is_left_out |= is_closed(given.set) || ends.into_iter().any(|end| is_in_closed_set_of_another(flow.inside.process, end));
        }
    }
}
