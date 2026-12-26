//! The members of a page's groups, and what was read of them.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::Item;
use super::below::Below;
use super::carry::Took;

/// The members of the page's groups, to any depth read: those of a group together and in the group's order, the groups in the page's order. **A group's members are read when it is asked for**
/// (`demand.rs`): what these lists give are the members read so far.
pub struct Members {
    /// For each top-level shape, by its place, the members it offers the pointer, once they were read. The scene built after this one shares them where they still hold (`carry.rs`).
    groups: Vec<Rc<OnceCell<Group>>>,
}

/// The members one top-level shape holds, at every depth.
pub(super) struct Group {
    pub(super) members: Vec<Item>,
    /// Where each `ID` is in `members`, the first with it.
    pub(super) index: HashMap<u32, usize>,
    /// What the groups among them that offer no members get from their members, and which groups were not read to their end, by `ID`.
    pub(super) inner: HashMap<u32, Below>,
    pub(super) took: Took,
}

impl Members {
    pub(super) fn new(groups: Vec<Rc<OnceCell<Group>>>) -> Members {
        Members { groups }
    }

    /// How many members were read.
    pub fn len(&self) -> usize {
        self.groups.iter().filter_map(|group| group.get()).map(|group| group.members.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    /// The members read.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Item> {
        self.groups.iter().filter_map(|group| group.get()).flat_map(|group| group.members.iter())
    }

    pub(super) fn groups(&self) -> &[Rc<OnceCell<Group>>] {
        &self.groups
    }

    pub(super) fn groups_mut(&mut self) -> &mut [Rc<OnceCell<Group>>] {
        &mut self.groups
    }
}
