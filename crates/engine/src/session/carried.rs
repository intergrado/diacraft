//! How far Auto Size has carried the drawing of each page, for a window whose views follow it (`docs/commands/page.md`).

use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use super::Session;
use super::saving::DocMark;
use crate::draw::Grown;

/// How far Auto Size has carried the drawing of each page of one document since the document came to the session, in paper inches: to the right and up when a page grew at its left or its bottom,
/// and back when those sheets went. Two of them, one read before a command and one after it, say how far the command had a page carried. Undo and redo change neither. Cheap to clone.
#[derive(Clone, Debug, Default)]
pub struct Carried {
    document: Weak<DocMark>,
    pages: Arc<BTreeMap<u32, (f64, f64)>>,
}

impl Carried {
    /// How far each page was carried since `before` was read, as `(page, (across, up))`: only pages that were. Nothing when `before` was read of another document.
    pub fn since(&self, before: &Carried) -> Vec<(u32, (f64, f64))> {
        if !self.document.ptr_eq(&before.document) || Arc::ptr_eq(&self.pages, &before.pages) {
            return Vec::new();
        }
        let was = |page: &u32| before.pages.get(page).copied().unwrap_or_default();
        let by = self.pages.iter().map(|(page, now)| (*page, (now.0 - was(page).0, now.1 - was(page).1)));
        by.filter(|(_, by)| *by != (0.0, 0.0)).collect()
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
pub(super) fn add(carried: &mut Arc<BTreeMap<u32, (f64, f64)>>, grown: &Grown) {
    for (page, by) in grown.carries().filter(|(_, by)| *by != (0.0, 0.0)) {
        let kept = Arc::make_mut(carried).entry(page).or_default();
        *kept = (kept.0 + by.0, kept.1 + by.1);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/carried/tests.rs"]
mod tests;
