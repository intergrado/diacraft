//! What Auto Size keeps for as long as one edit runs ([`crate::draw::settle::EditRoutes`]): the connectors the edit routed, which it looks at besides the shapes a command names or makes,
//! and what it did to the pages ([`Grown`]).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::Grown;
use super::grown::Added;

thread_local! {
    /// The growth of the edit running on this thread: `None` outside an edit, where nothing is kept.
    static GROWTH: RefCell<Option<EditGrowth>> = const { RefCell::new(None) };
}

/// The pages a command asked Auto Size on, the connectors the edit routed, by page, and what Auto Size did.
#[derive(Default)]
struct EditGrowth {
    asked: BTreeSet<u32>,
    routed: BTreeMap<u32, BTreeSet<u32>>,
    grown: Grown,
    /// The edit types into a shape, which changes no page's size.
    typing: bool,
}

/// An edit begins.
pub(crate) fn begin_route_growth() {
    GROWTH.with(|growth| *growth.borrow_mut() = Some(EditGrowth::default()));
}

/// The edit is over.
pub(crate) fn end_route_growth() {
    GROWTH.with(|growth| *growth.borrow_mut() = None);
}

/// The command of this edit grows page `page`, so its routed connectors count.
pub(crate) fn ask_route_growth(page: u32) {
    GROWTH.with(|growth| {
        if let Some(growth) = growth.borrow_mut().as_mut() {
            growth.asked.insert(page);
        }
    });
}

/// The edit routed the connectors `ids` of page `page`.
pub(crate) fn note_routed_connectors(page: u32, ids: impl IntoIterator<Item = u32>) {
    GROWTH.with(|growth| {
        if let Some(growth) = growth.borrow_mut().as_mut() {
            growth.routed.entry(page).or_default().extend(ids);
        }
    });
}

/// The edit types into a shape: no page loses a sheet for what that does to the shape.
pub(crate) fn note_typing() {
    GROWTH.with(|growth| {
        if let Some(growth) = growth.borrow_mut().as_mut() {
            growth.typing = true;
        }
    });
}

/// Auto Size did `added` to page `page`.
pub(super) fn note_grown(page: u32, added: Added) {
    GROWTH.with(|growth| {
        if let Some(growth) = growth.borrow_mut().as_mut() {
            growth.grown.add(page, added);
        }
    });
}

/// What Auto Size has done to the pages in this edit so far; nothing outside one.
pub(crate) fn grown_so_far() -> Grown {
    GROWTH.with(|growth| {
        let growth = growth.borrow();
        let Some(growth) = growth.as_ref() else { return Grown::default() };
        let mut grown = growth.grown.clone();
        grown.may_shrink = !growth.typing;
        grown
    })
}

/// The connectors routed on the pages the command asked for, taken: each is looked at once.
pub(super) fn take_routed_for_asked() -> Vec<(u32, Vec<u32>)> {
    GROWTH.with(|growth| {
        let mut growth = growth.borrow_mut();
        let Some(growth) = growth.as_mut() else { return Vec::new() };
        let asked = std::mem::take(&mut growth.asked);
        asked.into_iter().filter_map(|page| growth.routed.remove(&page).map(|ids| (page, ids.into_iter().collect()))).collect()
    })
}
