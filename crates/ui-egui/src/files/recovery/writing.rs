//! The writes of the recovery copies of the open drawings, one after the other on the worker of the window.

use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::guard::catch_panic;
use diacraft_engine::recovery::{Subject, Version};
use egui::Context;

use super::rounds::{self, Turn};
use super::store::{Slot, Snapshot};
use super::to_keep::ToKeep;
use super::{CopyOf, DrawingCopy, Finished, NotWritten, Retirement};
use crate::app::DiacraftApp;
use crate::state::drawings::ParkedDrawing;

/// How long after a write that could not start, or found no room until a stencil's copy gave way, it is tried again, on the window's clock.
const WRITE_RETRY: Duration = Duration::from_secs(2);

impl DiacraftApp {
    /// Looks at every open drawing and the stencils open for editing in it, and starts the write of the copy whose turn it is ([`rounds`]). One worker writes them all: the next follows when its
    /// answer comes. A write that cannot start leaves the turn to the next.
    pub(super) fn write_due_copies(&mut self, ctx: &Context, root: &Path) {
        let interval = self.follow_the_interval();
        let now = self.clock.now();
        let wait = Duration::from_secs(u64::from(interval) * 60);
        let copies = self.copies_to_keep();
        let mut due: Vec<bool> = copies.iter().map(|(of, version)| self.is_write_due(ctx, of, version.as_ref(), now, wait)).collect();
        if self.recovery.worker.is_some() {
            return;
        }
        let in_front = |of: &CopyOf| of.stencil.is_none() && self.drawings.front() == Some(of.drawing);
        let front = copies.iter().position(|(of, _)| in_front(of));
        while let Some((at, turn)) = rounds::next(&due, front, self.recovery.turn) {
            self.recovery.turn = turn;
            if let Some((of, _)) = copies.get(at)
                && self.write_copy(ctx, root, of, now, wait)
            {
                return;
            }
            // Each is tried once in a frame.
            if let Some(tried) = due.get_mut(at) {
                *tried = false;
            }
        }
        // Nobody waits: the next round starts with the one in front.
        self.recovery.turn = Turn::default();
    }

    /// The minutes between copies. A number that is new starts the wait of every copy again.
    pub(super) fn follow_the_interval(&mut self) -> u16 {
        let interval = self.recovery_interval();
        if interval > 0 && self.recovery.interval != interval {
            self.every_copy().for_each(DrawingCopy::restart_wait);
            self.recovery.interval = interval;
        }
        interval
    }

    /// The open drawings in the order of the row, then their stencils with changes, each with the version its copy is to hold: `None` for a drawing with nothing to keep. The copies of the stencils
    /// that have nothing to keep, or are closed, are let go.
    fn copies_to_keep(&mut self) -> Vec<(CopyOf, Option<Version>)> {
        let (mut drawings, mut stencils) = (Vec::new(), Vec::new());
        for id in self.drawings.row().to_vec() {
            let Some((session, copy)) = self.session_and_copy(id) else { continue };
            // The changes of its master windows count as the drawing's, whichever document is active: they are in its copy. A saved drawing whose file the system did not confirm keeps its copy
            // with none.
            let kept = session.drawing_needs_recovery() || copy.unconfirmed;
            drawings.push((CopyOf::from(id), kept.then(|| session.drawing_recovery_version())));
            stencils.extend(session.unsaved_for_recovery().into_iter().filter_map(|unsaved| match unsaved.subject {
                Subject::Stencil { id: stencil, .. } => Some((CopyOf::stencil(id, stencil), Some(unsaved.version))),
                Subject::Drawing => None,
            }));
        }
        self.list_the_box(&mut drawings, &mut stencils);
        for of in self.every_copied() {
            if of.stencil.is_some() && !stencils.iter().any(|(kept, _)| *kept == of) {
                self.retire_copies_of(&of);
            }
        }
        drawings.append(&mut stencils);
        drawings
    }

    /// Whether the copy of `of` is to be written now, to hold `version`. When it is not yet, a frame is asked for at the time it will be. The copy of a drawing with nothing to keep, which has no
    /// `version`, is let go. `wait` is the time between two copies, none when no copies are written.
    fn is_write_due(&mut self, ctx: &Context, of: &CopyOf, version: Option<&Version>, now: Duration, wait: Duration) -> bool {
        // The end of a save takes the copy away. One written meanwhile would be of the same drawing as the file.
        if self.is_saving(of.drawing) {
            return false;
        }
        // The first copy of a drawing that is being worked on waits as long as the next ones. One that nobody sees is not worked on: its first copy is due at once.
        let first = if self.drawings.front() == Some(of.drawing) { wait } else { Duration::ZERO };
        let Some(version) = version else {
            self.retire_copies_of(of);
            return false;
        };
        if wait.is_zero() {
            let own = self.let_checkpoint_go(of);
            self.take_copies_away(own);
            return false;
        }
        let Some(copy) = self.copy_of(of) else { return false };
        // What the store holds already is not written again, and asks for no frame.
        if !copy.needs_write(version) {
            return false;
        }
        match copy.due_in(now, first) {
            Some(left) => {
                ctx.request_repaint_after(left);
                false
            }
            None => true,
        }
    }

    /// What a write takes of `of`, whose drawing stays where it is: none when there is nothing to keep. Words that are only in an open box are in what is taken, and the box stays as it is.
    pub(super) fn to_keep(&self, of: &CopyOf) -> Option<ToKeep> {
        let Some(tried) = self.session_of_the_box(of) else { return self.kept_from(of, None) };
        let mut keep = self.kept_from(of, Some(&tried))?;
        keep.capture = keep.capture.of_version(self.version_of_copy(of));
        Some(keep)
    }

    /// [`DiacraftApp::to_keep`] from the session of the drawing, or from `tried` in its place.
    fn kept_from(&self, of: &CopyOf, tried: Option<&Session>) -> Option<ToKeep> {
        // A drawing in the window's fields for a visit has its own state there, and the one in front is parked in its place.
        let parked = self.drawings.parked(of.drawing).filter(|_| self.drawings.held() != Some(of.drawing));
        let own = parked.map_or(&self.session, ParkedDrawing::session);
        let time = own.now();
        let session = tried.unwrap_or(own);
        if let Some(stencil) = &of.stencil {
            let capture = session.recovery_capture_of_stencil(stencil)?;
            let Subject::Stencil { title, file, .. } = capture.subject() else { return None };
            let copies = parked.map_or(&self.recovery.stencils, ParkedDrawing::stencil_copies);
            let original = file.clone().or_else(|| copies.place(stencil).map(Path::to_path_buf));
            return Some(ToKeep { title: title.clone(), name: title.clone(), original, time, unconfirmed: false, capture });
        }
        let copy = parked.map_or(&self.recovery.copy, ParkedDrawing::copy);
        let title = parked.map_or_else(|| self.kept_drawing_name(), ParkedDrawing::kept_name);
        let name = parked.map_or_else(|| self.drawing_name(), ParkedDrawing::name);
        let unconfirmed = copy.unconfirmed && !session.drawing_is_dirty();
        // In a page a saved drawing has something to keep too, until the browser has taken its file.
        let of_saved = unconfirmed || self.keeps_copies_in_a_page();
        let capture = if of_saved { session.recovery_capture_of_saved() } else { session.recovery_capture() }?;
        let original = session.drawing_path().map(Path::to_path_buf);
        Some(ToKeep { capture, title, name, original, time, unconfirmed })
    }

    /// Starts the write of the copy of `of` on the worker, which is free: whether it started.
    fn write_copy(&mut self, ctx: &Context, root: &Path, of: &CopyOf, now: Duration, wait: Duration) -> bool {
        let keep = self.to_keep(of);
        let Some(copy) = self.copy_of(of) else { return false };
        copy.due_after(now, wait);
        // The next attempt is asked for before this one can fail: a failure that comes before the worker starts gives no answer to wake the window.
        ctx.request_repaint_after(wait);
        let Some(keep) = keep else { return false };
        let mut snapshot: Snapshot = keep.snapshot();
        let ToKeep { mut capture, name, .. } = keep;
        let version = capture.version().clone();
        // Creating only an empty slot is cheap. Hold the slot while sending file bytes to the worker.
        let slot = match copy.take_for_write(root) {
            Ok(slot) => slot,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                copy.due_after(now, WRITE_RETRY);
                ctx.request_repaint_after(WRITE_RETRY);
                return false;
            }
            Err(error) => {
                let words = NotWritten::of(&name, &error).words;
                if copy.is_new_failure(&words) {
                    self.set_notice(&words);
                }
                return false;
            }
        };
        // The slot goes to the job through a place that the window keeps a hold of: a job that does not start is dropped, and the slot with it, which would leave the copy in
        // its folder with no window to retire it, and the next copy in a folder of its own.
        let handed = Arc::new(Mutex::new(Some(slot)));
        let job_slot = Arc::clone(&handed);
        let started = self.recovery_work(ctx, move || {
            let Some(mut slot) = take_slot(&job_slot) else { return Finished::Nothing };
            let written = catch_panic(|| {
                snapshot.name_masters(&capture.take_in_windows());
                slot.write(&snapshot, |path| capture.write(path).map_err(io::Error::other))
            })
            .unwrap_or_else(|panic| Err(io::Error::other(panic)));
            Finished::Write { slot, version, result: written.map_err(|why| NotWritten::of(&name, &why)) }
        });
        if !started
            && let Some(slot) = take_slot(&handed)
            && let Some(copy) = self.copy_of(of)
        {
            copy.put_back(slot);
        }
        started
    }

    /// A write ended: its slot goes back to its drawing or its stencil, whose drawing may have gone to the back or come to the front while it ran, and a failure is said with the name.
    pub(super) fn write_finished(&mut self, slot: Slot, version: Version, result: Result<(), NotWritten>) {
        // A drawing always has its copy: where the store has no room for it, the copy of a stencil gives way and the drawing's is written again.
        let has_room_now = result.as_ref().is_err_and(|why| why.no_room) && self.is_slot_of_a_drawing(&slot) && self.leave_a_stencil_out();
        let now = self.clock.now();
        let Some(copy) = DrawingCopy::for_write(self.every_copy(), &slot) else {
            self.recovery.let_go = None;
            self.take_copies_away([Retirement::of_slot(slot)]);
            return;
        };
        match copy.write_ended(slot, version, result) {
            Ok(()) => {
                // The copy the drawing was opened from is older than this one: a start would offer the drawing twice.
                let older = copy.retire_opened();
                self.take_copies_away(older);
            }
            Err(_) if has_room_now => copy.due_after(now, WRITE_RETRY),
            Err(NotWritten { words, .. }) => {
                if copy.is_new_failure(&words) {
                    self.set_notice(&words);
                }
            }
        }
    }

    /// Whether `slot` is that of an open drawing's copy, and not of a stencil's.
    fn is_slot_of_a_drawing(&mut self, slot: &Slot) -> bool {
        let row = self.drawings.row().to_vec();
        row.into_iter().any(|id| self.session_and_copy(id).is_some_and(|(_, copy)| copy.slot_path.as_deref() == Some(slot.path())))
    }

    /// Lets the copy of a stencil go, the last one first, so that the store has room for a drawing's, and says once which stencil has none. → whether there was one.
    fn leave_a_stencil_out(&mut self) -> bool {
        let is_stored = |app: &mut DiacraftApp, of: &CopyOf| {
            of.stencil.as_ref().is_some_and(|id| app.stencil_copies(of.drawing).is_some_and(|stencils| stencils.is_stored(id)))
        };
        let Some(of) = self.every_copied().into_iter().rev().find(|of| is_stored(self, of)) else { return false };
        let gone = self.let_copies_go(&of);
        self.take_copies_away(gone);
        let words = NotWritten::for_room(&self.stencil_title(&of)).words;
        let (now, wait) = (self.clock.now(), Duration::from_secs(u64::from(self.recovery_interval()) * 60));
        if let Some(copy) = self.copy_of(&of) {
            copy.due_after(now, wait);
            if copy.is_new_failure(&words) {
                self.set_notice(&words);
            }
        }
        true
    }

    /// What the window calls the stencil of `of`.
    fn stencil_title(&self, of: &CopyOf) -> String {
        let session = self.drawings.parked(of.drawing).map_or(&self.session, ParkedDrawing::session);
        let stencil = session.editable_stencils().find(|stencil| Some(stencil.id) == of.stencil.as_deref());
        stencil.map_or_else(String::new, |stencil| stencil.title.to_owned())
    }
}

/// Takes the slot out of the place it was handed in.
fn take_slot(place: &Mutex<Option<Slot>>) -> Option<Slot> {
    place.lock().unwrap_or_else(PoisonError::into_inner).take()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/writing/tests.rs"]
mod tests;
