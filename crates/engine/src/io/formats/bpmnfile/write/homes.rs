//! What holds each thing of a page in the file, and what holds two of them.

use std::collections::HashMap;

use super::stands::{Owner, Stands};

/// Where something of a page stands in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Home {
    /// In a process or a sub-process.
    In(Owner),
    /// In the collaboration of the page, as its pools and its message flows do.
    Between,
    /// At the root of the file, as a message.
    Root,
}

/// What holds each thing of one page in the file.
pub(super) struct Homes<'p> {
    stands: &'p Stands,
    /// Whether the page is what a sub-process holds.
    is_embedded: bool,
    /// Whether the page has a collaboration.
    has_collaboration: bool,
    /// The process of each data element that stands in no pool and is joined to a step of one, by its place in `ProcessGraph::elements`.
    moved: HashMap<usize, Owner>,
}

impl<'p> Homes<'p> {
    pub(super) fn new(stands: &'p Stands, is_embedded: bool, has_collaboration: bool) -> Homes<'p> {
        Homes { stands, is_embedded, has_collaboration, moved: HashMap::new() }
    }

    /// Says that the page has a collaboration, for the file has a message flow of it.
    pub(super) fn have_collaboration(&mut self) {
        self.has_collaboration = true;
    }

    /// Puts the data element `data`, which stands in no pool, in the process of the step `step`. The first step that is said counts.
    pub(super) fn move_data(&mut self, data: usize, step: usize) {
        if self.element(data) == Some(Owner::Page)
            && let Some(process) = self.element(step).map(|owner| self.process_of(owner))
        {
            self.moved.entry(data).or_insert(process);
        }
    }

    /// What holds the element `at`; `None` for one that is not in the file.
    pub(super) fn element(&self, at: usize) -> Option<Owner> {
        let stand = self.stands.element(at)?;
        Some(self.moved.get(&at).copied().unwrap_or_else(|| stand.owner(self.is_embedded)))
    }

    /// Whether `owner` is a process, and no sub-process.
    pub(super) fn is_process(&self, owner: Owner) -> bool {
        match owner {
            Owner::Page => !self.is_embedded,
            Owner::Pool(_) => true,
            Owner::Inside(_) => false,
        }
    }

    /// Whether what `inner` holds is in the sub-process `sub_process` too.
    pub(super) fn is_in(&self, inner: Owner, sub_process: usize) -> bool {
        self.upward(inner).any(|owner| owner == Owner::Inside(sub_process))
    }

    /// Where a sequence flow from the step `from` to the step `to` stands: in the innermost sub-process that holds both, else in the process of its source.
    pub(super) fn of_sequence(&self, from: usize, to: usize) -> Option<Owner> {
        let (from, to) = self.element(from).zip(self.element(to))?;
        Some(self.common(from, to).unwrap_or_else(|| self.process_of(from)))
    }

    /// Where an association between two things stands: where a sequence flow would, but in the collaboration when the two are in two processes, or one is a pool, a message flow or a message.
    /// A page without a collaboration keeps an association of a message in what holds the other end.
    pub(super) fn of_association(&self, from: Home, to: Home) -> Home {
        match (from, to) {
            (Home::In(from), Home::In(to)) => self.common(from, to).map_or(Home::Between, Home::In),
            (Home::Root, other) | (other, Home::Root) if !self.has_collaboration => {
                if other == Home::Root {
                    Home::In(Owner::Page)
                } else {
                    other
                }
            }
            _ => Home::Between,
        }
    }

    /// The innermost thing that holds both what `one` holds and what `other` holds; `None` when they are in two processes.
    fn common(&self, one: Owner, other: Owner) -> Option<Owner> {
        let (mut one, mut other) = (one, other);
        for _ in 0..=self.stands.elements.len().saturating_mul(2) {
            if one == other {
                return Some(one);
            }
            // The deeper of the two goes up first, so that both meet at the first thing that holds them.
            if self.depth(one) >= self.depth(other) { one = self.outer(one)? } else { other = self.outer(other)? }
        }
        None
    }

    /// The process that `owner` is or is in. What a page of a sub-process holds is in the page.
    fn process_of(&self, owner: Owner) -> Owner {
        self.upward(owner).last().unwrap_or(owner)
    }

    /// `owner` and everything that holds it, from the inside to the outside.
    fn upward(&self, owner: Owner) -> impl Iterator<Item = Owner> {
        std::iter::successors(Some(owner), |owner| self.outer(*owner)).take(self.stands.elements.len().saturating_add(1))
    }

    /// What holds the sub-process `owner`; `None` for a process. No sub-process holds itself, so that a walk outward ends before it has seen all.
    fn outer(&self, owner: Owner) -> Option<Owner> {
        let Owner::Inside(sub_process) = owner else { return None };
        self.stands.element(sub_process).map(|stand| stand.owner(self.is_embedded))
    }

    /// How many sub-processes `owner` is, itself and those that hold it.
    fn depth(&self, owner: Owner) -> usize {
        let Owner::Inside(sub_process) = owner else { return 0 };
        self.stands.element(sub_process).map_or(0, |stand| stand.depth.saturating_add(1))
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/homes/tests.rs"]
mod tests;
