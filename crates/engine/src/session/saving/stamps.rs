//! The questions a save and a session ask of the content stamp of a drawing.

use std::sync::{Arc, Mutex};

use diacraft_doc::Document;
use diacraft_doc::stamp::Stamp;
use diacraft_sheetxml::model::StampCost;

use crate::file::OpenFile;
use crate::memory::Budget;
use crate::nativefile::{self, StampWork};

/// A drawing, its file and what a pass that fingerprints it is held to and counted in: what the questions about its content stamp are asked of.
pub(in crate::session) struct Stamps<'a> {
    pub doc: &'a Arc<Document>,
    pub source: Option<&'a OpenFile>,
    pub budget: &'a Budget,
    pub work: &'a Mutex<StampWork>,
}

impl Stamps<'_> {
    /// The document a pending stamp keeps ([`crate::Session::content_stamp`]).
    fn kept_read(&self) -> Option<Arc<Document>> {
        self.source.and_then(|file| file.content_stamp_cell().read_model())
    }

    fn note(&self, cost: StampCost) {
        if let Ok(mut work) = self.work.lock() {
            *work = work.with(cost);
        }
    }

    /// The stamp of `doc`, counted; `None` when it cannot be made beside what the process holds.
    fn made_of(&self, doc: &Document) -> Option<Stamp> {
        let (stamp, cost) = nativefile::stamp_of(doc, self.budget.held())?;
        self.note(cost);
        Some(stamp)
    }

    /// The stamp of the content as it was read: [`crate::Session::content_stamp`].
    pub(in crate::session) fn content_stamp(&self) -> Option<Stamp> {
        self.source?.content_stamp_cell().resolve(|read| self.made_of(read))
    }

    /// Whether the content is as it was read: [`crate::Session::content_unchanged`].
    pub(in crate::session) fn content_unchanged(&self) -> Option<bool> {
        if self.kept_read().is_some_and(|read| Arc::ptr_eq(&read, self.doc)) {
            return Some(true);
        }
        let stored = self.content_stamp()?;
        let now = self.made_of(self.doc);
        if self.source.zip(now).is_some_and(|(file, now)| file.content_stamp_cell().is_as_opened(now)) {
            return Some(true);
        }
        nativefile::content_unchanged(Some(stored), now)
    }

    /// Whether the drawing, which is saved, is the content its stamp says, so that a save that only gives it a new modified time may take the stamp again (that time is the one difference
    /// of an unedited visit). The pending stamp's own document needs no pass; a drawing whose stamp is known costs one.
    pub(super) fn is_as_stamped(&self) -> bool {
        if self.kept_read().is_some_and(|read| Arc::ptr_eq(&read, self.doc)) {
            return true;
        }
        // A stamp still pending is that of another document than this one.
        !self.source.is_some_and(|file| file.content_stamp_cell().is_pending()) && self.content_unchanged() == Some(true)
    }

    /// The stamp of the drawing's content with `at` as its modified time; `None` when it cannot be fingerprinted beside what the process holds.
    pub(super) fn stamp_at(&self, at: &Arc<str>) -> Option<Stamp> {
        self.made_of(&crate::view::with_modified(Arc::clone(self.doc), Some(at)))
    }
}
