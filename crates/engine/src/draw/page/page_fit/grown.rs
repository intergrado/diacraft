//! What Auto Size did to the pages in an edit, or in the edits of an undo group so far: how much each page gained and how far its drawing was carried.

use std::collections::BTreeMap;

use crate::draw::route::P;

/// What Auto Size did to the pages, by page, in paper inches.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Grown {
    pages: BTreeMap<u32, Added>,
    /// Whether an edit other than typing was made, after which a page may lose the sheets that hold nothing.
    pub(crate) may_shrink: bool,
}

/// What Auto Size did to one page, in paper inches: less than 0 for sheets that went.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Added {
    /// How far the drawing was carried.
    pub(crate) carry: P,
    /// How much wider and how much taller the page became.
    pub(crate) size: P,
}

impl Grown {
    /// Auto Size did `added` to page `page`.
    pub(super) fn add(&mut self, page: u32, added: Added) {
        let sum = |a: P, b: P| (a.0 + b.0, a.1 + b.1);
        let kept = self.pages.entry(page).or_default();
        *kept = Added { carry: sum(kept.carry, added.carry), size: sum(kept.size, added.size) };
    }

    /// Takes in what Auto Size did in a later edit.
    pub(crate) fn take_in(&mut self, later: &Grown) {
        for (page, added) in &later.pages {
            self.add(*page, *added);
        }
        self.may_shrink |= later.may_shrink;
    }

    /// What Auto Size did to page `page`.
    pub(super) fn on(&self, page: u32) -> Added {
        self.pages.get(&page).copied().unwrap_or_default()
    }

    /// How far the drawing of each page was carried.
    pub(crate) fn carries(&self) -> impl Iterator<Item = (u32, P)> + '_ {
        self.pages.iter().map(|(page, added)| (*page, added.carry))
    }
}
