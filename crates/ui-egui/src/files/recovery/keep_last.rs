//! A drawing that is let go without saving keeps its last version for a while (gives the box; how long, how many and where
//! are ours): when somebody said to let it go (Don't Save, a program's `discard`), or when a program puts another drawing in its place. The version is taken before the
//! drawing goes and written by a thread ([`super::keeping`]); the list of recovery copies holds it in its part "Closed without saving".

use std::time::Duration;

use diacraft_i18n::{reason, tl};
use egui::Context;

use super::Finished;
use super::kept_drawing::KeptDrawing;
use super::store::{Deadline, LOCK_WAIT};
use crate::app::DiacraftApp;
use crate::state::drawings::DrawingId;

/// How long the end of the program waits for the versions of the drawings closed without saving, all of them together. What is not written by then has the interval's last copy.
pub(super) const EXIT_KEEP_WAIT: Duration = Duration::from_secs(5);

impl DiacraftApp {
    /// Whether the box "Keep the last version of a drawing I close without saving" is ticked, as it is at first.
    pub(crate) fn keeps_last_version(&self) -> bool {
        match self.prefs() {
            Some(profile) => profile.get().interface.keep_last_version,
            None => self.recovery.keep.unwrap_or(true),
        }
    }

    /// Ticks or clears the box. A window with no settings keeps it for its run. The browser has no such box.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_keep_last_version(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.keep_last_version = on);
            }
            None => self.recovery.keep = Some(on),
        }
    }

    /// Whether this window keeps the last version of a drawing that is closed without saving: the desktop program, with a recovery store and the box ticked.
    pub(crate) fn keeps_versions(&self) -> bool {
        self.recovery.root().is_some() && !self.browser_files() && self.keeps_last_version()
    }

    /// The drawing in the window's fields goes, as the person or a program asked: with its last version kept where somebody said to let its changes go, and its copies retired. The stencils open for
    /// editing in it go with it: no version is kept of a stencil, and their copies are retired.
    pub(crate) fn let_the_drawing_go(&mut self) {
        let kept = if self.saving.closing.drawing_was_discarded() { self.take_for_keeping() } else { None };
        self.retire_recovery_of_all();
        self.keep_the_replaced(kept);
    }

    /// Takes the last version of the drawing in the window's fields, the changes of its master windows with it, and what of it the store holds: none for a drawing with no changes of its own, and for a
    /// window that keeps none.
    pub(crate) fn take_for_keeping(&mut self) -> Option<KeptDrawing> {
        if !self.keeps_versions() || !self.session.drawing_is_dirty() {
            return None;
        }
        let keep = self.to_keep(&self.drawings.held()?.into())?;
        let closed = self.recent().now();
        Some(KeptDrawing::new(keep, &mut self.recovery.copy, closed))
    }

    /// Writes the version of a drawing that has gone, if there is one, and says so.
    pub(crate) fn keep_the_replaced(&mut self, kept: Option<KeptDrawing>) {
        let Some(kept) = kept else { return };
        // i18n: {name}: the name of a drawing.
        let words = tl!("Closed {name} without saving. File, Recover keeps it for 7 days.").replace("{name}", kept.name());
        // The words first: a write that cannot start takes their place with its own.
        self.set_notice(&words);
        self.start_keeping(vec![kept], Deadline::after(LOCK_WAIT));
    }

    fn start_keeping(&mut self, drawings: Vec<KeptDrawing>, until: Deadline) {
        let Some(root) = self.recovery.root() else { return };
        let wake = self.board.context();
        if let Err(why) = self.recovery.keeping.start(root, drawings, until, wake) {
            // i18n: {error}: the reason, from the system.
            self.set_notice(&tl!("The last version could not be kept: {error}").replace("{error}", &reason(&why.to_string())));
        }
    }

    /// Before the command `id` puts another drawing in the place of the one in front: what is kept of the one there, with the generation of the window before it.
    pub(crate) fn before_a_replacement(&mut self, id: &str) -> Option<(u64, KeptDrawing)> {
        if !matches!(id, "file.new" | "file.open") {
            return None;
        }
        let kept = self.take_for_keeping()?;
        Some((self.ui.generation, kept))
    }

    /// After that command: a drawing that was replaced keeps its version, and one that stayed gets back what was taken of it.
    pub(crate) fn after_a_replacement(&mut self, taken: Option<(u64, KeptDrawing)>) {
        let Some((generation, kept)) = taken else { return };
        if self.ui.generation == generation {
            kept.give_back(&mut self.recovery.copy);
        } else {
            self.keep_the_replaced(Some(kept));
        }
    }

    /// Takes what the writes of kept versions said: a failure in words, and a look at the store for the list.
    pub(super) fn advance_keeping(&mut self) {
        for failure in self.recovery.keeping.take_ended() {
            if let Some(words) = failure {
                self.set_notice(&words);
            }
            self.recovery.scan = true;
        }
    }

    /// Whether the end of the program writes a version of some drawing, so that the window is hidden while it does.
    pub(crate) fn keeps_at_exit(&self) -> bool {
        if !self.keeps_versions() {
            return false;
        }
        let front = self.session.drawing_is_dirty() && self.saving.closing.drawing_was_discarded();
        let behind = self.drawings.row().iter().filter_map(|id| self.drawings.parked(*id));
        front || behind.into_iter().any(|parked| parked.session().drawing_is_dirty() && parked.is_discarded())
    }

    /// Hides the window that closes, while the versions of its drawings are written after it.
    pub(crate) fn hide_while_keeping(&self, ctx: &Context) {
        if self.keeps_at_exit() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }

    /// The versions of the drawings whose changes the person let go at the end of the program, the one in front first and then the others in the order of the row, marked in the store
    /// before anything else. → the drawings, which keep their copies, and their versions.
    pub(super) fn take_for_keeping_at_exit(&mut self, until: Deadline) -> (Vec<DrawingId>, Vec<KeptDrawing>) {
        let (mut ids, mut kept) = (Vec::new(), Vec::new());
        if !self.saving.may_close || !self.keeps_versions() {
            return (ids, kept);
        }
        self.wait_for_the_copy_being_written(until);
        let front = self.drawings.front();
        let behind: Vec<DrawingId> = self.drawings.row().iter().copied().filter(|id| Some(*id) != front).collect();
        for id in front.into_iter().chain(behind) {
            let taken = self.in_drawing(id, |app| app.saving.closing.drawing_was_discarded().then(|| app.take_for_keeping()).flatten());
            if let Some(drawing) = taken.flatten() {
                ids.push(id);
                kept.push(drawing);
            }
        }
        kept.iter().for_each(KeptDrawing::mark);
        if let Some(root) = self.recovery.root() {
            kept.iter_mut().for_each(|drawing| drawing.claim(&root, until));
        }
        (ids, kept)
    }

    /// A copy that is being written has its slot with the worker, which gives it back when the write ends: waited for until `until`, so that the version goes into it.
    fn wait_for_the_copy_being_written(&mut self, until: Deadline) {
        let front = self.saving.closing.drawing_was_discarded() && self.recovery.copy.is_writing();
        let behind = self.drawings.row().iter().filter_map(|id| self.drawings.parked(*id));
        if !(front || behind.into_iter().any(|parked| parked.is_discarded() && parked.copy().is_writing())) {
            return;
        }
        let Some(worker) = self.recovery.worker.take() else { return };
        match worker.recv_timeout(until.left()) {
            Ok(Finished::Write { slot, version, result }) => self.write_finished(slot, version, result),
            _ => self.recovery.worker = Some(worker),
        }
    }

    /// Writes the versions that the end of the program keeps, and waits for those that are being written, until `until` at most.
    pub(super) fn finish_keeping_at_exit(&mut self, drawings: Vec<KeptDrawing>, until: Deadline) {
        if !drawings.is_empty() {
            self.start_keeping(drawings, until);
        }
        if !self.recovery.keeping.wait(until) {
            log::warn!(
                "versions of drawings closed without saving were not written when the window closed: the interval's last copies stand for them"
            );
        }
    }
}
