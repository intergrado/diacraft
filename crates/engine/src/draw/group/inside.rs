//! The group a command runs inside (`shape.in_group`; `docs/commands/shapes.md`, "A command inside a group").
//!
//! While an [`Inside`] is in use on a thread, **what a command looks for on the page it looks for among the group's members** ([`list`]): the snap, a selection by type or by region and the
//! neighbours of AutoConnect. **What an edit makes at the page's top level goes into the group, in the step of the edit** ([`gather`]), by the work of Add to Group, so that it draws where
//! it was put. A command that names a shape finds it wherever it is, as ever, and with nothing in use every one of these reads the page as it is.

mod in_use;

pub use in_use::InUse;

use std::cell::RefCell;
use std::collections::HashSet;

use diacraft_doc::{Document, Owner, ShapeList, ShapeRef};

use crate::draw::members::add_to_group;
use crate::draw::protect::{refusal, split_ungroup};
use crate::draw::{Problem, layers};

thread_local! {
    /// The group that what runs on this thread runs inside.
    static NOW: RefCell<Option<Inside>> = const { RefCell::new(None) };
}

/// A group that a command runs inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inside {
    /// The page the group is on.
    pub page: u32,
    /// The group's `ID`.
    pub group: u32,
}

impl Inside {
    /// Runs what follows on this thread inside the group, for as long as what this gives lives.
    pub fn enter(self) -> InUse {
        InUse::of(Some(self))
    }

    /// As [`Inside::enter`] for the group `group` of `page`, and with none for the page itself, whatever is in use now.
    pub(crate) fn enter_as(page: u32, group: Option<u32>) -> InUse {
        InUse::of(group.map(|group| Inside { page, group }))
    }

    /// The group that what runs on this thread runs inside, when it is on `page`.
    pub(crate) fn group_on(page: u32) -> Option<u32> {
        NOW.with(|now| *now.borrow()).filter(|inside| inside.page == page).map(|inside| inside.group)
    }
}

/// The shapes of `page` a command looks among, and the path of the list they are in: the members of `group`, or the page's top-level shapes when none is named. `None` for a page that is not
/// there, and for a group that is not on it.
pub(crate) fn list(doc: &Document, page: u32, group: Option<u32>) -> Option<(Vec<u32>, &ShapeList)> {
    let Some(group) = group else { return Some((Vec::new(), &doc.page(page)?.shapes)) };
    let at = doc.find_shape(Owner::Page(page), group)?;
    let members = &doc.shape(&at)?.children;
    Some((at.path, members))
}

/// Where the shape at place `index` of the list at `path` is on `page`.
pub(crate) fn place(page: u32, path: &[u32], index: usize) -> Option<ShapeRef> {
    let mut path = path.to_vec();
    path.push(u32::try_from(index).ok()?);
    Some(ShapeRef { owner: Owner::Page(page), path })
}

/// Puts the shapes that are new at the top level of the page of `next`, and nowhere on that page of `before`, into the group the command runs inside: what the command made, and not what it took
/// out of the group. Nothing is done with no group in use, when there is no such shape, and when the command took the group itself away. A group that cannot take one refuses the whole edit,
/// in the words of Add to Group.
pub(crate) fn gather(next: &mut Document, before: &Document) -> Result<(), Problem> {
    let Some(Inside { page, group }) = NOW.with(|now| *now.borrow()) else { return Ok(()) };
    let Some(now) = next.page(page) else { return Ok(()) };
    let owner = Owner::Page(page);
    let had: HashSet<u32> = before.page(page).map(|page| page.shapes.iter().map(|shape| shape.id).collect()).unwrap_or_default();
    let is_made = |id: u32| !had.contains(&id) && before.find_shape(owner, id).is_none();
    let made: Vec<u32> = now.shapes.iter().filter(|shape| !shape.del && is_made(shape.id)).map(|shape| shape.id).collect();
    take_in(next, page, group, &made)
}

/// Puts the shapes `ids` of the page's top level into the group `group`, however deep it lies in other groups, in front of its members. A group that is not there takes nothing.
pub(crate) fn take_in(doc: &mut Document, page: u32, group: u32, ids: &[u32]) -> Result<(), Problem> {
    let owner = Owner::Page(page);
    let Some(at) = doc.find_shape(owner, group).filter(|_| !ids.is_empty()) else { return Ok(()) };
    // A group on a locked layer is not edited, as Add to Group refuses it.
    if let Some((id, layer)) = layers::first_locked(doc, page, &[group])? {
        return Err(Problem::failed(layers::locked_words(id, &layer)));
    }
    // A group whose LockGroup is on, and a group inside one, take no member.
    let (free, passed) = split_ungroup(doc, page, &[group])?;
    if free.is_empty() && !passed.is_empty() {
        return Err(refusal(&passed, "changed"));
    }
    // Add to Group takes the shapes beside the group, so they go in one group after the other.
    let round = (1..=at.path.len()).filter_map(|depth| Some(ShapeRef { owner, path: at.path.get(..depth)?.to_vec() }));
    let holders: Vec<u32> = round.filter_map(|holder| doc.shape(&holder).map(|shape| shape.id)).collect();
    for holder in holders {
        add_to_group(doc, page, holder, ids)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/inside/tests.rs"]
mod tests;
