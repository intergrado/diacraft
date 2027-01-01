//! The pages a session reads for the snap, kept for the revision, and read by its strengths.

use std::sync::Arc;

use crate::Session;
use crate::snap::{SnapPage, SnapSettings};

impl Session {
    /// For as long as the value lives, the questions about shapes asked on this thread are answered by the session's kept index of its pages, which reads only the parts of a page
    /// an edit changed. A window holds one for a frame: finding a shape by its `ID` then costs the change and not the page.
    #[must_use = "the index is used while the value lives"]
    pub fn page_questions(&self) -> impl Sized + 'static {
        crate::draw::page_index::InUse::enter(&self.page_index)
    }

    /// Page `page` of the open document as a snap reads it, **kept for the revision** it was read at: the window makes its index of the shapes and the
    /// targets on this very read, off its own thread, and the commands that snap find it with [`Session::kept_snap_page`]. A read already kept for the revision, the page and the
    /// document's snap settings is given back; an edit has moved the revision, and the old one is dropped. **A read made while a command runs is not kept** (a command that fails
    /// puts the revision back, and another document can come to the revision the failed one reached). `None` with no document, or no such page.
    pub fn snap_page(&self, page: u32) -> Option<Arc<SnapPage>> {
        let doc = self.document()?;
        let settings = self.by_snap_strength(|| SnapSettings::of(doc));
        if let Some(kept) = self.reads.get(self.revision, page, &settings) {
            return Some(kept);
        }
        let read = Arc::new(SnapPage::read(doc, page)?);
        if self.depth == 0 && self.group.is_none() {
            self.reads.keep(self.revision, page, settings, Arc::clone(&read));
        }
        Some(read)
    }

    /// The read of `page` kept for the document as it is, if there is one, and none otherwise (a cold page: the caller reads as it did before the cache). The commands that snap
    /// look here first, and count what they found ([`crate::snap::counts`]).
    pub fn kept_snap_page(&self, page: u32) -> Option<Arc<SnapPage>> {
        let doc = self.document()?;
        let found = self.reads.get(self.revision, page, &self.by_snap_strength(|| SnapSettings::of(doc)));
        crate::snap::reads::count(|c| if found.is_some() { c.kept_found += 1 } else { c.kept_missing += 1 });
        found
    }
}
