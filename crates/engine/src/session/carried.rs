//! How far Auto Size has carried the drawing of each page, for a window whose views follow it (`docs/commands/page.md`).

use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use super::Session;
use super::saving::DocMark;
use crate::draw::Grown;

/// A carry below this, in paper inches, is the rounding of two sizes.
const NOISE: f64 = 1.0e-6;

/// How far Auto Size has carried the drawing of each page of one document since the document came to the session, in paper inches: to the right and up when a page grew at its left or its bottom,
/// and back when those sheets went. Two of them, one read before a command and one after it, say how far the command had a page carried. An Undo and a Redo bring back the figure of the document
/// they bring. Cheap to clone.
#[derive(Clone, Debug, Default)]
pub struct Carried {
    document: Weak<DocMark>,
    pages: Tally,
}

/// How far each page's drawing was carried, shared, so that a copy costs nothing: what the session holds and what a step of the history keeps.
pub(super) type Tally = Arc<BTreeMap<u32, (f64, f64)>>;

impl Carried {
    /// How far each page was carried since `before` was read, as `(page, (across, up))`: only pages that were. Nothing when `before` was read of another document.
    pub fn since(&self, before: &Carried) -> Vec<(u32, (f64, f64))> {
        if !self.document.ptr_eq(&before.document) || Arc::ptr_eq(&self.pages, &before.pages) {
            return Vec::new();
        }
        // (An Undo can take a page's figure away again: the pages of both are asked.)
        let of = |pages: &Tally, page: &u32| pages.get(page).copied().unwrap_or_default();
        let gone = before.pages.keys().filter(|page| !self.pages.contains_key(*page));
        let by = self.pages.keys().chain(gone).map(|page| {
            let (now, was) = (of(&self.pages, page), of(&before.pages, page));
            (*page, (now.0 - was.0, now.1 - was.1))
        });
        // (A sheet that goes is measured on the page's size as it is written, to nine places: what comes and goes may differ by that rounding, which is no carry.)
        by.filter(|(_, by)| by.0.abs() > NOISE || by.1.abs() > NOISE).collect()
    }
}

impl Session {
    /// How far Auto Size has carried the drawing of each page so far; nothing with no document open.
    pub fn carried(&self) -> Carried {
        self.state
            .as_ref()
            .map_or_else(Carried::default, |state| Carried { document: Arc::downgrade(&state.mark), pages: Arc::clone(&state.carried) })
    }
}

/// Adds to `carried` what Auto Size carried in an edit.
pub(super) fn add(carried: &mut Tally, grown: &Grown) {
    for (page, by) in grown.carries().filter(|(_, by)| *by != (0.0, 0.0)) {
        let kept = Arc::make_mut(carried).entry(page).or_default();
        *kept = (kept.0 + by.0, kept.1 + by.1);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/carried/tests.rs"]
mod tests;
