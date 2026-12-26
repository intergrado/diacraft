//! The last version of a drawing that is let go without saving: taken before the drawing goes, and written by a thread into a slot of the store.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use diacraft_engine::guard::catch_panic;
use diacraft_engine::recovery::Capture;
use diacraft_engine::shown;
use diacraft_i18n::{reason, tl};
use jiff::Timestamp;

use super::DrawingCopy;
use super::store::{self, Deadline, NoRoom, Record, Slot, Snapshot};
use super::to_keep::ToKeep;

/// What is kept of one drawing, and what of it the store has already.
pub(crate) struct KeptDrawing {
    /// The drawing's name, as the window says it.
    name: String,
    snapshot: Snapshot,
    capture: Capture,
    /// The slot of the drawing's recovery copy: none for a drawing that has none, or whose copy a write holds, and one is made.
    slot: Option<Slot>,
    /// The copy the drawing was opened from, with its lease, which goes once this version is there.
    opened: Option<(Record, File)>,
    /// The folder of a copy that a write holds, which goes once this version is there.
    writing: Option<PathBuf>,
    /// When the drawing was closed.
    closed: Timestamp,
}

impl KeptDrawing {
    /// Takes the last version of the drawing in the window's fields out of `keep` and `copy`.
    pub(super) fn new(keep: ToKeep, copy: &mut DrawingCopy, closed: Timestamp) -> KeptDrawing {
        let snapshot = keep.snapshot();
        KeptDrawing {
            name: keep.title,
            snapshot,
            capture: keep.capture,
            writing: copy.writing_folder(),
            slot: copy.take_slot(),
            opened: copy.opened_record.take(),
            closed,
        }
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn closed(&self) -> Timestamp {
        self.closed
    }

    /// Gives `copy` back what was taken of it, for a drawing that stayed.
    pub(super) fn give_back(self, copy: &mut DrawingCopy) {
        if let Some(slot) = self.slot {
            copy.return_slot(slot);
        }
        copy.opened_record = self.opened;
    }

    /// Marks what the drawing has in the store as closed without saving, so that a version that is not written has an earlier copy filed under it.
    pub(super) fn mark(&self) {
        for folder in self.slot.as_ref().map(Slot::path).into_iter().chain(self.earlier()) {
            if let Err(why) = store::mark_closed(folder, self.closed) {
                log::warn!("a copy could not be marked as closed without saving: {why}");
            }
        }
    }

    /// The folders of the other copies of the drawing.
    fn earlier(&self) -> impl Iterator<Item = &Path> {
        let opened = self.opened.as_ref().and_then(|(record, _)| record.drawing.parent());
        opened.into_iter().chain(self.writing.as_deref())
    }

    /// Makes the slot of a drawing that has none, waiting for the store until `until` at most.
    pub(super) fn claim(&mut self, root: &Path, until: Deadline) {
        match self.take_slot(root, until) {
            Ok(slot) => self.slot = Some(slot),
            Err(why) => log::warn!("a drawing closed without saving has no slot in the recovery store: {why}"),
        }
    }

    /// The drawing's slot, or a new one that is marked.
    fn take_slot(&mut self, root: &Path, until: Deadline) -> io::Result<Slot> {
        if let Some(slot) = self.slot.take() {
            return Ok(slot);
        }
        let slot = Slot::create_within(root, until.left())?;
        store::mark_closed(slot.path(), self.closed)?;
        Ok(slot)
    }

    /// Writes the version and lets go of the slot's lock, so that the list finds it. The other copies of the drawing go once this one is there. → the slot's folder, or the words for a
    /// drawing that was not kept, whose earlier copies stay.
    pub(super) fn write(mut self, root: &Path, until: Deadline) -> Result<PathBuf, String> {
        self.mark();
        let written = self.take_slot(root, until).and_then(|mut slot| {
            slot.wait_at_most(until.left());
            let (snapshot, capture) = (&mut self.snapshot, &mut self.capture);
            catch_panic(|| {
                // The changes of its master windows are in the version as they are in a recovery copy.
                snapshot.name_masters(&capture.take_in_windows());
                slot.write(snapshot, |path| capture.write(path).map_err(io::Error::other))
            })
            .unwrap_or_else(|panic| Err(io::Error::other(panic)))?;
            Ok(slot.path().to_path_buf())
        });
        match written {
            Ok(folder) => {
                for earlier in self.earlier() {
                    // Marked retired, a copy is offered no more, and the next look at the store takes it away.
                    if let Err(why) = Slot::retire(earlier) {
                        log::warn!("an earlier copy of a drawing closed without saving could not be retired: {why}");
                    }
                }
                Ok(folder)
            }
            Err(why) => Err(not_kept(&self.name, &why)),
        }
    }
}

/// What is said of the drawing `name`, closed without saving, whose last version was not kept.
fn not_kept(name: &str, why: &io::Error) -> String {
    let name = shown(name, 200);
    if NoRoom::caused(why) {
        // i18n: {name}: the name of a drawing.
        tl!("The last version of {name} was not kept: the recovery store has no room for it.").replace("{name}", &name)
    } else {
        // i18n: {name}: the name of a drawing. {error}: the reason, from the system or the store.
        tl!("The last version of {name} was not kept: {error}").replace("{error}", &reason(&why.to_string())).replace("{name}", &name)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/kept_drawing/tests.rs"]
mod tests;
