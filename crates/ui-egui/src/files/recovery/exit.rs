//! What becomes of the recovery copies when the window ends.

use std::path::Path;
use std::time::Duration;

use super::keep_last::EXIT_KEEP_WAIT;
use super::store::{Deadline, Slot};
use super::{CopyOf, Finished, Retirement};
use crate::app::DiacraftApp;
use crate::state::drawings::{DrawingId, ParkedDrawing};

/// How long a window that closes waits for the store to take its copies away, all of them together (the store's lock is held by a window that writes a copy, at most one at a time
/// and for as long as it takes to stage a drawing of at most 64 MB). A person does not notice the close taking this long, and a copy that is still locked after it is left
/// marked retired, which the next start removes without offering it.
pub(super) const EXIT_WAIT: Duration = Duration::from_secs(2);

impl DiacraftApp {
    /// The window is closing: **what is typed in an open box is sent first**, as leaving the box sends it, so that a drawing whose words are only there has a change and no copy of it is
    /// taken away. The copies of its drawings are taken away before this returns, as the process may end as soon as the window does and a thread would end
    /// with it. Every step waits until the same time, `EXIT_WAIT` from now, and a copy that is still locked then stays marked retired: the next start takes it away and
    /// offers nothing. So **every copy is marked before the first is taken away**.
    ///
    /// **A drawing or a stencil with unsaved changes keeps its copy when no question about it was answered** (a program's `app.quit`, or any way the window ends that asked nothing): nobody said
    /// to throw it away, and the next start offers it. Each copy goes or stays by itself.
    ///
    /// **A drawing whose changes the person let go keeps its last version** (`keep_last.rs`): each is marked in the store before anything else is done, and written after the other
    /// copies have gone, within [`EXIT_KEEP_WAIT`] for all of them. A stencil keeps none.
    ///
    /// The copies of a page stay as they are: a page that ends asked nobody (`retire_page_copies_at_close`).
    pub(crate) fn retire_recovery_at_exit(&mut self) {
        // The window may end while a drawing behind is in its fields for a moment.
        self.end_visit();
        if self.recovery.root().is_none() {
            return;
        }
        self.commit_pending_text();
        let keep_until = Deadline::after(self.recovery.keep_wait.unwrap_or(EXIT_KEEP_WAIT));
        let (kept, versions) = self.take_for_keeping_at_exit(keep_until);
        let until = Deadline::after(self.recovery.exit_wait.unwrap_or(EXIT_WAIT));
        self.recovery.cleaning.mark_all(until);
        let mut going = self.recovery.cleaning.take_failed();
        for of in self.every_copied() {
            let is_kept = of.stencil.is_none() && kept.contains(&of.drawing);
            if !is_kept && self.ends_without_copy(&of) {
                going.extend(self.let_copies_go(&of));
            }
        }
        // A copy that is being written has its slot with the worker. The marker keeps the write from publishing, and the slot comes back when the write ends.
        let being_written = self.recovery.let_go.take();
        for folder in going.iter().map(Retirement::folder).chain(being_written.as_deref()) {
            mark(folder, until);
        }
        for copy in going {
            left_marked(copy.take_away(until.left()));
        }
        if being_written.is_some() {
            self.take_back_slot(until);
        }
        // The removals a save or a new drawing began on threads of their own are waited for too: they would end with the process.
        if !self.recovery.cleaning.wait(until) {
            log::warn!("recovery cleanup still ran when the window closed: the next start finishes it");
        }
        self.finish_keeping_at_exit(versions, keep_until);
    }

    /// Whether the copy goes with the window: what it is of has no unsaved changes, or the person said what is to become of them. That of a drawing whose save has not ended stays: its file may not
    /// be whole.
    pub(super) fn ends_without_copy(&self, of: &CopyOf) -> bool {
        if of.stencil.is_none() && self.is_saving(of.drawing) {
            return false;
        }
        let session = self.drawings.parked(of.drawing).map_or(&self.session, ParkedDrawing::session);
        let keeps = match &of.stencil {
            Some(stencil) => session.stencil_needs_recovery(stencil),
            None => session.drawing_needs_recovery(),
        };
        !keeps || self.is_answered_for(of.drawing)
    }

    /// Whether the person said what is to become of every change made in the drawing `id`. The answers about the one in front let the window close (`may_close`,
    /// [`DiacraftApp::watch_close`]); those about a drawing behind are with that drawing.
    fn is_answered_for(&self, id: DrawingId) -> bool {
        self.saving.may_close && self.drawings.parked(id).is_none_or(ParkedDrawing::is_answered_for)
    }

    /// The slot of a copy that was being written, which the worker gives back when the write ends: waited for until `until`, and taken away.
    fn take_back_slot(&mut self, until: Deadline) {
        let Some(worker) = self.recovery.worker.take() else { return };
        if let Ok(Finished::Write { slot, .. }) = worker.recv_timeout(until.left()) {
            left_marked(Retirement::of_slot(slot).take_away(until.left()));
        }
    }
}

/// Marks the copy in `folder` retired: whether it is. The disk is waited for while there is time until `until`; a marker that is only written outlives the program, though perhaps no loss
/// of power.
pub(super) fn mark(folder: &Path, until: Deadline) -> bool {
    let marked = if until.left().is_zero() { Slot::mark(folder).map(drop) } else { Slot::retire(folder) };
    if let Err(why) = &marked {
        log::warn!("a recovery copy could not be marked retired when the window closed: {why}");
    }
    marked.is_ok()
}

/// What a removal that could not finish says: the copy is marked retired, so the next start takes it away without offering it.
fn left_marked(result: std::io::Result<()>) {
    if let Err(why) = result {
        log::warn!("recovery cleanup deferred to the next start: {why}");
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/exit/tests.rs"]
mod tests;
