//! The recovery copies of a session: what of its documents a worker saves, without changing the session, and how a copy that was read comes back into one.
//!
//! The drawing and each stencil open for editing has a copy of its own. The changes of a master window go into the copy of what its master belongs to, so an owner with no change of its own
//! has a copy while one of its windows has. Every answer is worked out from the versions of the documents, whichever of them is active.

use std::sync::Arc;

use diacraft_doc::{Document, MasterMark};
use serde_json::json;

use super::{DocId, DocKind, Held, Session, State};
use crate::error::{Result, failed};
use crate::recovery::pending_masters::PendingWindow;
use crate::recovery::{Capture, Recovered, Subject, Unsaved, Version};

/// What the refusals of a copy name as their command.
const CMD: &str = "recovery.open";

/// The most characters of the title a recovered stencil is listed by.
const MOST_TITLE_CHARS: usize = 128;

impl Session {
    /// Everything of the session that only its memory holds, as recovery copies keep it: the drawing, then each stencil open for editing in the order they were opened, where the document or
    /// one of its master windows has changes. It reads no document.
    pub fn unsaved_for_recovery(&self) -> Vec<Unsaved> {
        self.recovery_owners().filter(|owner| self.has_changes(owner)).filter_map(|owner| self.unsaved_of(&owner)).collect()
    }

    /// Whether the drawing, or a master window of one of its masters, has changes that a recovery copy keeps.
    pub fn drawing_needs_recovery(&self) -> bool {
        self.has_changes(&DocId::Drawing)
    }

    /// The version of the drawing and of its master windows with changes, which a recovery worker compares.
    pub fn drawing_recovery_version(&self) -> Version {
        self.recovery_version_of(&DocId::Drawing)
    }

    /// Whether the stencil `id` that is open for editing, or a master window of one of its masters, has changes that a recovery copy keeps.
    pub fn stencil_needs_recovery(&self, id: &str) -> bool {
        self.has_changes(&DocId::Stencil(id.to_owned()))
    }

    /// [`Session::drawing_recovery_version`] of the stencil `id` that is open for editing.
    pub fn stencil_recovery_version(&self, id: &str) -> Version {
        self.recovery_version_of(&DocId::Stencil(id.to_owned()))
    }

    /// The snapshots of [`Session::unsaved_for_recovery`]. Each shares its documents with the session: what costs time is done where it is written.
    pub fn recovery_captures(&self) -> Vec<Capture> {
        self.recovery_owners().filter(|owner| self.has_changes(owner)).filter_map(|owner| self.captured(&owner)).collect()
    }

    /// A snapshot of the drawing with its unsaved changes, and those of its master windows, that a recovery worker can save without changing this session: none when there are no such changes.
    /// **It is the drawing's, whichever document is active:** a master window's changes are the window's until Update, so the copy holds them beside the drawing and not in its place.
    pub fn recovery_capture(&self) -> Option<Capture> {
        self.has_changes(&DocId::Drawing).then(|| self.captured(&DocId::Drawing)).flatten()
    }

    /// [`Session::recovery_capture`] of the drawing whether or not it has unsaved changes: for a file that the system did not confirm is on the disk, whose copy is kept until a
    /// later save is safe.
    pub fn recovery_capture_of_saved(&self) -> Option<Capture> {
        self.captured(&DocId::Drawing)
    }

    /// [`Session::recovery_capture`] of the stencil `id` that is open for editing.
    pub fn recovery_capture_of_stencil(&self, id: &str) -> Option<Capture> {
        let owner = DocId::Stencil(id.to_owned());
        self.has_changes(&owner).then(|| self.captured(&owner)).flatten()
    }

    /// The documents that have a recovery copy of their own.
    fn recovery_owners(&self) -> impl Iterator<Item = DocId> {
        let stencils = self.side.slots.iter().filter(|slot| slot.id.kind() == DocKind::Stencil).map(|slot| slot.id.clone());
        std::iter::once(DocId::Drawing).chain(stencils)
    }

    /// The master windows of the masters of `owner` that have changes, each with the `ID` of its master, in the order they were opened.
    fn changed_windows(&self, owner: &DocId) -> impl Iterator<Item = (u32, &MasterMark, &State)> {
        let windows = self.side.slots.iter().filter(move |slot| slot.id.kind() == DocKind::Master && slot.info.owner.as_ref() == Some(owner));
        windows.filter_map(|slot| Some((slot.info.master?, &slot.info.mark, self.state_of(&slot.id).filter(|state| state.is_unsaved())?)))
    }

    fn has_changes(&self, owner: &DocId) -> bool {
        self.state_of(owner).is_some_and(State::is_unsaved) || self.changed_windows(owner).next().is_some()
    }

    fn recovery_version_of(&self, owner: &DocId) -> Version {
        let own = self.state_of(owner).map(|state| Arc::downgrade(&state.doc));
        own.into_iter().chain(self.changed_windows(owner).map(|(_, _, state)| Arc::downgrade(&state.doc))).collect()
    }

    /// What `owner` is and its version: none for a document that is not open.
    fn unsaved_of(&self, owner: &DocId) -> Option<Unsaved> {
        let subject = match owner {
            DocId::Drawing => Subject::Drawing,
            DocId::Stencil(id) => Subject::Stencil {
                id: id.clone(),
                title: self.side.slot(owner)?.info.title.clone(),
                file: self.stencils().get(id).and_then(|held| held.file_path()).map(std::path::Path::to_path_buf),
            },
            DocId::Master(_) => return None,
        };
        Some(Unsaved { subject, version: self.recovery_version_of(owner) })
    }

    /// The snapshot of `owner` and its changed master windows: none for a drawing with no page.
    fn captured(&self, owner: &DocId) -> Option<Capture> {
        let state = self.state_of(owner)?;
        if owner == &DocId::Drawing && state.doc.pages.is_empty() {
            return None;
        }
        let windows: Vec<PendingWindow> = self
            .changed_windows(owner)
            .map(|(master, mark, state)| PendingWindow { master, mark: mark.clone(), doc: Arc::clone(&state.doc) })
            .collect();
        let held = self.changed_windows(owner).fold(state.held.bytes, |sum, (_, _, state)| sum.saturating_add(state.held.bytes));
        Some(Capture {
            unsaved: self.unsaved_of(owner)?,
            doc: Arc::clone(&state.doc),
            baseline: state.baseline.clone(),
            ids: state.given_ids.clone(),
            windows,
            _memory: crate::memory::Hold::new(held),
        })
    }

    /// Open a recovered model already read by the worker, with no bound file or fabricated undo step. The drawing keeps the title the copy holds: it is
    /// the file's Title property, which a save writes, so the window names a recovered drawing itself.
    ///
    /// # Errors
    /// In words: the copy is a stencil's, or the drawing that is open may not be replaced.
    pub fn accept_recovery(&mut self, recovered: Recovered) -> Result<()> {
        if recovered.is_stencil() {
            return Err(failed(CMD, "This recovery copy holds a stencil, not a drawing."));
        }
        let Recovered { read: recovered, _memory, .. } = recovered;
        self.replace_document(CMD, recovered.doc)?;
        self.seed_ledger(&recovered.opened.state.ledger);
        let state = self.state.as_mut().ok_or_else(|| failed(CMD, "the recovered drawing was not installed"))?;
        state.be_unsaved();
        self.publish_held();
        Ok(())
    }

    /// Lists the stencil of a copy already read by the worker, open for editing, with no file and unsaved, beside the stencils that are open. → its id in `stencil.list`. The drawing and the other
    /// stencils stay as they are. A session with no drawing gets a new blank one first, as every stencil is beside a drawing.
    ///
    /// # Errors
    /// In words: the copy is a drawing's, or as many stencils are open as may be.
    pub fn accept_recovered_stencil(&mut self, recovered: Recovered) -> Result<String> {
        if !recovered.is_stencil() {
            return Err(failed(CMD, "This recovery copy holds a drawing, not a stencil."));
        }
        self.room_for_a_stencil(CMD)?;
        if self.state.is_none() {
            self.execute("file.new", &json!({}))?;
        }
        let Recovered { read, title, _memory } = recovered;
        let named = title.unwrap_or_else(|| read.doc.title.to_string());
        let mut state = State::fresh(Arc::new(read.doc));
        for (page, mark) in &read.opened.state.ledger.0 {
            state.raise_mark(*page, *mark);
        }
        state.be_unsaved();
        let titled = Some(crate::text::shown(named.trim(), MOST_TITLE_CHARS)).filter(|title| !title.is_empty());
        self.add_editable(CMD, state, titled).map(|stencil| stencil.id().to_owned())
    }
}

impl State {
    /// Makes the document one that no file holds: it is unsaved until a save, whatever is undone.
    fn be_unsaved(&mut self) {
        self.clean = Arc::new(Document::new_blank());
        self.held = Held::of([&*self.doc, &*self.clean]);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/side/recovery/tests.rs"]
mod tests;
