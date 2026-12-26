//! The recovery copy of one drawing, or of one stencil open for editing: its slot in the store, when its next write is due, why it is kept and the copy it was opened from.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use diacraft_engine::recovery::Version;

use super::store::{Record, Slot};
use super::{NotWritten, PageCopy, Retirement};

/// The recovery copy of one drawing, or of one stencil open for editing: what is said of the drawing below is said of the stencil then. It moves with its drawing
/// (`std::mem::swap`), so it holds nothing of the window, and a drawing with no copy is `DrawingCopy::default()`, which costs nothing.
#[derive(Default)]
pub(crate) struct DrawingCopy {
    pub(super) slot: Option<Slot>,
    /// The folder of the copy, kept while a write holds the slot: a write that ends is this copy's when its slot is in this folder.
    pub(super) slot_path: Option<PathBuf>,
    /// When the next write is due, on the window's clock.
    pub(super) deadline: Option<Duration>,
    /// The version of the drawing that is in the store: of the last write, or of the copy the drawing was opened from.
    pub(super) saved_version: Version,
    /// The drawing was saved, and the system did not confirm that the file is on the disk: the copy is kept though the drawing has no unsaved changes.
    pub(super) unconfirmed: bool,
    /// The copy is to be written again whatever it holds, so that it says the above.
    pub(super) owed: bool,
    /// The copy the drawing was opened from, locked until the drawing is saved or replaced, or has a newer copy.
    pub(super) opened_record: Option<(Record, File)>,
    /// What was said of the last write that failed: the same is not said again at every interval.
    failure: Option<String>,
    /// The copy in the store of a page.
    pub(super) page: PageCopy,
}

impl DrawingCopy {
    /// The copy among `copies` that the write with `slot` is for: none when its copy was retired while it ran.
    pub(super) fn for_write<'a>(copies: impl IntoIterator<Item = &'a mut DrawingCopy>, slot: &Slot) -> Option<&'a mut DrawingCopy> {
        copies.into_iter().find(|copy| copy.slot_path.as_deref() == Some(slot.path()))
    }

    /// How long until the next write is due: `None` when it is due now. The first look starts the wait of `wait`, where none is under way.
    pub(super) fn due_in(&mut self, now: Duration, wait: Duration) -> Option<Duration> {
        self.due_at(now, wait).checked_sub(now).filter(|left| !left.is_zero())
    }

    /// When the next write is due. The first look starts the wait of `wait`, where none is under way.
    pub(super) fn due_at(&mut self, now: Duration, wait: Duration) -> Duration {
        *self.deadline.get_or_insert(now.saturating_add(wait))
    }

    /// The next write is due `wait` after `now`.
    pub(super) fn due_after(&mut self, now: Duration, wait: Duration) {
        self.deadline = Some(now.saturating_add(wait));
    }

    /// The wait for the next write starts again at the next look. A write that is due at once stays so.
    pub(super) fn restart_wait(&mut self) {
        self.deadline = self.deadline.filter(Duration::is_zero);
    }

    /// The drawing goes to the back with the content `version`: what the store does not hold of it is written at once, and not when the interval ends, as a drawing that nobody
    /// sees seldom changes and one write is then enough.
    pub(crate) fn drawing_was_hidden(&mut self, version: &Version) {
        if self.needs_write(version) {
            self.deadline = Some(Duration::ZERO);
        }
    }

    /// The drawing was saved and the system did not confirm the file: the copy is kept until a later save is safe, and a write is due at once.
    pub(super) fn keep_unconfirmed(&mut self) {
        self.unconfirmed = true;
        self.owed = true;
        self.deadline = Some(Duration::ZERO);
    }

    /// The drawing's file is safe: nothing keeps the copy but the drawing's own unsaved changes.
    pub(super) fn confirmed(&mut self) {
        self.unconfirmed = false;
        self.owed = false;
    }

    /// Whether the store holds `version` of the drawing.
    pub(super) fn holds(&self, version: &Version) -> bool {
        version.is(&self.saved_version)
    }

    /// Whether a write of the drawing with the content `version` has something to keep. In front or behind is not asked: a drawing that nobody sees is changed by a program.
    pub(super) fn needs_write(&self, version: &Version) -> bool {
        self.owed || !self.holds(version)
    }

    /// Takes the slot for a write: the copy's own, or a new one in the store at `root` for a drawing with no copy. The copy names its folder while the write
    /// holds the slot.
    pub(super) fn take_for_write(&mut self, root: &Path) -> io::Result<Slot> {
        let slot = self.slot.take().map(Ok).unwrap_or_else(|| Slot::create(root))?;
        self.slot_path = Some(slot.path().to_path_buf());
        self.owed = false;
        Ok(slot)
    }

    /// Puts back the slot of a write that did not start.
    pub(super) fn put_back(&mut self, slot: Slot) {
        self.slot = Some(slot);
    }

    /// A write of this copy ended: its slot is back, and after a success the copy holds `version`. The answer is the write's, for the window to say a
    /// failure.
    pub(super) fn write_ended(&mut self, slot: Slot, version: Version, result: Result<(), NotWritten>) -> Result<(), NotWritten> {
        self.put_back(slot);
        if result.is_ok() {
            self.write_kept(version);
        }
        result
    }

    /// The copy holds `version` now.
    pub(super) fn write_kept(&mut self, version: Version) {
        self.saved_version = version;
        self.failure = None;
    }

    /// Whether `words` of a write that failed are to be said: once, until a write works or fails for another reason.
    pub(super) fn is_new_failure(&mut self, words: &str) -> bool {
        self.failure.replace(words.to_owned()).as_deref() != Some(words)
    }

    /// Whether a write holds the copy's slot.
    pub(super) fn is_writing(&self) -> bool {
        self.slot_path.is_some() && self.slot.is_none()
    }

    /// The folder of the copy that a write holds, none when no write does.
    pub(super) fn writing_folder(&self) -> Option<PathBuf> {
        self.slot_path.clone().filter(|_| self.slot.is_none())
    }

    /// Takes the slot that no write holds, so that the last version of the drawing can be written in it.
    pub(super) fn take_slot(&mut self) -> Option<Slot> {
        let slot = self.slot.take()?;
        self.slot_path = None;
        Some(slot)
    }

    /// Puts back the slot of [`DrawingCopy::take_slot`], for a drawing that stayed.
    pub(super) fn return_slot(&mut self, slot: Slot) {
        self.slot_path = Some(slot.path().to_path_buf());
        self.slot = Some(slot);
    }

    /// Lets the copy of the drawing go, with the wait and the version it held. The answer is the copy for the window to mark and take away: none when there is none, or when a write
    /// holds its slot, which comes back as no drawing's when the write ends.
    pub(super) fn retire_checkpoint(&mut self) -> Option<Retirement> {
        self.slot_path = None;
        self.deadline = None;
        self.saved_version = Version::default();
        self.failure = None;
        self.confirmed();
        self.slot.take().map(Retirement::of_slot)
    }

    /// Lets the copy go that the drawing was opened from. The answer is that copy for the window to mark and take away, none when the drawing was opened from none.
    pub(super) fn retire_opened(&mut self) -> Option<Retirement> {
        let (record, lease) = self.opened_record.take()?;
        Retirement::of_opened(record, lease)
    }

    /// The drawing was opened from the copy `record`, which `lease` keeps from other windows, and has the content `version`: the store holds it until it is changed.
    pub(super) fn take_opened(&mut self, record: Record, lease: File, version: Version) {
        self.opened_record = Some((record, lease));
        self.saved_version = version;
    }

    /// [`DrawingCopy::take_opened`] of the copy `record` of a page's store, which this page holds since it was read: it is the drawing's own copy from now on, and the next write goes over it.
    pub(super) fn take_opened_in_page(&mut self, record: &Record, version: Version) {
        self.page.id = Some(record.page_id().to_owned());
        self.saved_version = version;
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/drawing_copy/tests.rs"]
mod tests;
