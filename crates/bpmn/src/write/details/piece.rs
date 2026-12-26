//! A detail on its way to one element of the file, with what the writer says beside it.

use super::detail::{Detail, What};
use super::references::Entry;
use crate::write::model::{Key, Role};
use crate::write::part::Place;

/// A detail on its way to one element of the file.
pub(super) struct Piece<'f, 'a> {
    pub(super) detail: &'f Detail<'a>,
    pub(super) holder: Key,
    pub(super) entry: Entry,
    /// The element that it goes to, by its number, and the process that this stands in.
    pub(super) visit: usize,
    pub(super) process: Option<usize>,
    /// Whether that element got a new id.
    pub(super) is_new: bool,
    /// Where its elements and its words begin among those of all.
    pub(super) inner: usize,
    pub(super) words: usize,
    /// What the writer says itself in its place. The detail is left out when it says something else.
    pub(super) own: Option<String>,
    /// The word that is written for its value.
    pub(super) says: Option<&'static str>,
    /// The role of a row that it says, in the place of the writer's own.
    pub(super) role: Option<Role>,
    /// The definition of an event that it says, in the place of the writer's own.
    pub(super) trigger: Option<Place>,
    pub(super) is_out: bool,
    /// Whether it or something of it was left out, which its holder is told.
    pub(super) lacks: bool,
}

impl Piece<'_, '_> {
    /// The root element that it is, by its place in the file to write.
    pub(super) fn root(&self) -> Option<usize> {
        if let Entry::Root(at) = self.entry { Some(at) } else { None }
    }

    /// Whether it is a child called `name` of the element that it goes to.
    pub(super) fn is_child(&self, name: &str) -> bool {
        self.root().is_none() && matches!(self.detail.what, What::Child { el, .. } if el.is(name))
    }

    /// Whether it is what an activity has for its data: its inputs, its outputs and their sets.
    pub(super) fn is_specification(&self) -> bool {
        self.is_child("ioSpecification")
    }
}
