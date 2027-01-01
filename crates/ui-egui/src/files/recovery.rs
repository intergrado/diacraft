//! AutoRecover. Timers use the testable window clock. On the desktop package work is a worker job; in a page it is done between two frames (`page_store.rs`).
//!
//! Every open drawing has a copy, and on the desktop so has every stencil open for editing in one: each is written, let go and offered by itself. The changes of a master window are in the copy of
//! what its master belongs to. A drawing closed without saving keeps its last version on the desktop for a while ([`keep_last`]), and a stencil does not.

mod after_save;
mod card_rows;
mod cleaning;
mod copy_of;
mod drawing_copy;
mod exit;
mod finished;
mod interval;
mod keep_last;
mod keeping;
mod kept_drawing;
mod kept_questions;
mod not_written;
mod open_box;
mod opening;
mod pace;
mod page_store;
mod place;
mod retirement;
mod rounds;
mod running;
mod stencil_copies;
mod store;
mod to_keep;
mod writing;

pub(crate) use drawing_copy::DrawingCopy;
pub(crate) use interval::first_minutes;
pub(crate) use stencil_copies::StencilCopies;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::file_access::{Access, ScopeHandle, allow_entry};
use diacraft_i18n::{reason, tl};
use egui::Context;

use crate::app::DiacraftApp;
use crate::state::drawings::DrawingId;
use cleaning::Cleaning;
use copy_of::CopyOf;
use finished::Finished;
use keeping::Keeping;
use kept_questions::Question;
use not_written::NotWritten;
use page_store::{PageCopy, PageStore};
use place::Place;
use retirement::Retirement;
use rounds::Turn;
use running::Running;
use store::{Deadline, Record};

/// How long after a scan that failed the next one starts, on the window's clock. The copies are still on disk, and what stopped the scan (another window that holds the
/// store for a long time, a folder that is not there yet) may be over.
const SCAN_RETRY: Duration = Duration::from_secs(30);

/// How many times the scan of the store is tried in all: the failure of the last is said, and the next start lists the copies.
const SCAN_TRIES: u8 = 3;

/// How long after a copy could not be marked retired it is tried again, on the window's clock.
const RETIRE_RETRY: Duration = Duration::from_secs(30);

#[derive(Default)]
pub(crate) struct Recovery {
    place: Option<Place>,
    /// What the window asked of the store of its page.
    pages: PageStore,
    /// The copy of the drawing in front. Each of the others is with its drawing (`ParkedDrawing`).
    copy: DrawingCopy,
    /// The copies of the stencils open for editing in the drawing in front.
    stencils: StencilCopies,
    /// The one worker of the window, which writes the copies in turn.
    worker: Option<mpsc::Receiver<Finished>>,
    /// Whose turn it was.
    turn: Turn,
    /// The folder of a copy that was let go while the worker wrote it: the slot comes back when the write ends.
    let_go: Option<PathBuf>,
    interval: u16,
    /// The minutes between copies of a window with no settings, set by `window.recoveryInterval` for its run.
    minutes: Option<u16>,
    records: Vec<Record>,
    scan: bool,
    /// When a scan that failed starts again, on the window's clock.
    scan_retry: Option<Duration>,
    /// How many scans have failed since one answered.
    scan_failures: u8,
    offers_open: bool,
    error: Option<String>,
    /// How long a closing window waits for the store: `None` is [`exit::EXIT_WAIT`], and a test sets a number of its own.
    exit_wait: Option<Duration>,
    /// How a job is started: `None` is [`start_thread`].
    starter: Option<Starter>,
    cleaning: Cleaning,
    /// When the copies that could not be marked retired are tried again, on the window's clock.
    retire_retry: Option<Duration>,
    /// Whether the store has been listed: the card opens by itself only at the first list, for the copies that a crash left.
    listed: bool,
    /// The box of a window with no settings, set for its run.
    keep: Option<bool>,
    /// How long the end of the program waits for the versions of drawings closed without saving: `None` is [`keep_last::EXIT_KEEP_WAIT`], and a test sets a number of its own.
    keep_wait: Option<Duration>,
    keeping: Keeping,
    /// The question before kept versions are taken away, when one is on the screen.
    question: Option<Question>,
    /// Set by the answer that takes them away, until the worker is free: the roots of the press.
    remove_kept: Option<ScopeHandle>,
}

/// How a job is put on a thread of its own: [`start_thread`], or what a test puts in its place.
type Starter = fn(Box<dyn FnOnce() + Send>) -> io::Result<()>;

impl Recovery {
    /// Swaps the copies of the drawing in the window and of its stencils with those of a drawing that comes in its place.
    pub(crate) fn swap_copies(&mut self, drawing: &mut DrawingCopy, stencils: &mut StencilCopies) {
        std::mem::swap(&mut self.copy, drawing);
        std::mem::swap(&mut self.stencils, stencils);
    }
}

impl DiacraftApp {
    pub(crate) fn recovery_available(&self) -> bool {
        !self.recovery.records.is_empty()
    }

    /// Whether `window.recover` can run: only with copies to list, as the File view's Recover entry is greyed without them.
    pub(crate) fn recover_verdict(&self) -> std::result::Result<(), String> {
        if self.recovery_available() { Ok(()) } else { Err("no recovery copies are listed".to_owned()) }
    }

    pub(crate) fn show_recovery(&mut self) {
        self.recovery.offers_open = self.recovery_available();
    }

    pub(crate) fn recovery_modal_open(&self) -> bool {
        self.recovery.offers_open || self.recovery.question.is_some()
    }

    /// The window's recovery as the window state says it: the minutes between copies (0: off), how many copies the list holds, how many of them are versions of drawings closed without saving, whether
    /// the card is open, and for each row what it is a copy of and when its drawing was closed (null for a copy of a crash). **No row has a name or a file:** a program reads the state, and the drawings
    /// may be outside the folders it may read.
    pub(crate) fn recovery_state(&self) -> serde_json::Value {
        let row = |record: &Record| serde_json::json!({"kind": record.info.as_ref().map(|info| info.kind), "closed": record.closed.map(|at| at.to_string())});
        let rows: Vec<serde_json::Value> = self.recovery.records.iter().map(row).collect();
        serde_json::json!({
            "interval": self.recovery_interval(),
            "copies": rows.len(),
            "kept": self.kept_versions(),
            "rows": rows,
            "card": self.recovery.offers_open,
        })
    }

    /// A saved or intentionally replaced drawing is no longer a recovery candidate. Its copies are the window's no more at once: they are marked retired and taken away on a thread
    /// of their own, so that no frame waits for the disk. Those of its stencils stay.
    pub(crate) fn retire_recovery(&mut self) {
        if let Some(id) = self.drawings.held() {
            self.retire_copies_of(&id.into());
        }
        // What was said of the copies of the drawing that is gone is not said of the next one.
        self.recovery.copy.page = PageCopy::default();
    }

    /// [`DiacraftApp::retire_recovery`] of the drawing and of every stencil open in it, for a drawing that is taken out of the window.
    pub(crate) fn retire_recovery_of_all(&mut self) {
        let Some(id) = self.drawings.held() else { return };
        for of in self.every_copied().into_iter().filter(|of| of.drawing == id) {
            self.retire_copies_of(&of);
        }
        self.recovery.copy.page = PageCopy::default();
    }

    /// Lets the copies of `of` go and takes them away, in front or behind.
    fn retire_copies_of(&mut self, of: &CopyOf) {
        let copies = self.let_copies_go(of);
        self.take_copies_away(copies);
        if let Some(id) = &of.stencil
            && let Some(stencils) = self.stencil_copies(of.drawing)
        {
            stencils.forget(id);
        }
    }

    /// Lets the copies of `of` go, its own and the one it was opened from. → the copies to mark and take away.
    fn let_copies_go(&mut self, of: &CopyOf) -> Vec<Retirement> {
        let own = self.let_checkpoint_go(of);
        let opened = self.copy_of(of).and_then(DrawingCopy::retire_opened);
        if let Some(opened) = &opened {
            self.recovery.records.retain(|item| item.drawing.parent() != Some(opened.folder()));
        }
        own.into_iter().chain(opened).collect()
    }

    /// Lets the copy go that the window wrote of `of`. → the copy to mark and take away, none when a write holds it.
    fn let_checkpoint_go(&mut self, of: &CopyOf) -> Option<Retirement> {
        self.let_page_copy_go(of);
        let copy = self.copy_of(of)?;
        let written = copy.is_writing().then(|| copy.slot_path.clone()).flatten();
        let own = copy.retire_checkpoint();
        if written.is_some() {
            self.recovery.let_go = written;
        }
        own
    }

    fn take_copies_away(&mut self, copies: impl IntoIterator<Item = Retirement>) {
        for copy in copies {
            self.recovery.cleaning.start(copy, self.board.context());
        }
    }

    /// The session of the open drawing `id` and its recovery copy, in front or behind.
    fn session_and_copy(&mut self, id: DrawingId) -> Option<(&Session, &mut DrawingCopy)> {
        if self.drawings.held() == Some(id) {
            return Some((&self.session, &mut self.recovery.copy));
        }
        self.drawings.parked_mut(id).map(|parked| parked.session_and_copy())
    }

    /// The copies of the stencils open for editing in the drawing `id`, in front or behind.
    fn stencil_copies(&mut self, id: DrawingId) -> Option<&mut StencilCopies> {
        if self.drawings.held() == Some(id) {
            return Some(&mut self.recovery.stencils);
        }
        self.drawings.parked_mut(id).map(|parked| parked.stencil_copies_mut())
    }

    /// The copy of `of`: none when its drawing is not open.
    fn copy_of(&mut self, of: &CopyOf) -> Option<&mut DrawingCopy> {
        match &of.stencil {
            Some(id) => self.stencil_copies(of.drawing).map(|stencils| stencils.of(id)),
            None => self.session_and_copy(of.drawing).map(|(_, copy)| copy),
        }
    }

    /// The copies of the window: those of the open drawings, and of their stencils.
    fn every_copy(&mut self) -> impl Iterator<Item = &mut DrawingCopy> {
        std::iter::once(&mut self.recovery.copy).chain(self.recovery.stencils.iter_mut()).chain(self.drawings.recovery_copies())
    }

    /// What the copies of the window are of: the open drawings in the order of the row, then the stencils that have a copy, those of the first drawing first.
    fn every_copied(&mut self) -> Vec<CopyOf> {
        let row = self.drawings.row().to_vec();
        let mut all: Vec<CopyOf> = row.iter().copied().map(CopyOf::from).collect();
        for drawing in row {
            let stencils = self.stencil_copies(drawing);
            all.extend(stencils.into_iter().flat_map(|stencils| stencils.ids().cloned().map(move |id| CopyOf::stencil(drawing, id))));
        }
        all
    }

    /// Says that a copy could not be marked retired, and tries again [`RETIRE_RETRY`] later. Until then it is no copy of the window: its folder is written no more.
    fn retry_retirements(&mut self, ctx: &Context) {
        let Some(why) = self.recovery.cleaning.failure() else { return };
        let now = self.clock.now();
        let at = match self.recovery.retire_retry {
            Some(at) => at,
            None => {
                // i18n: {why}: the reason, from the system.
                self.set_notice(&tl!("Could not retire the recovery copy: {why}").replace("{why}", &reason(&why)));
                now.saturating_add(RETIRE_RETRY)
            }
        };
        match at.checked_sub(now).filter(|left| !left.is_zero()) {
            Some(left) => {
                self.recovery.retire_retry = Some(at);
                ctx.request_repaint_after(left);
            }
            None => {
                self.recovery.retire_retry = None;
                let copies = self.recovery.cleaning.take_failed();
                self.take_copies_away(copies);
            }
        }
    }

    /// Starts `work` on a thread of its own: whether it started. A job that did not start is dropped with what it held.
    fn recovery_work(&mut self, ctx: &Context, work: impl FnOnce() -> Finished + Send + 'static) -> bool {
        let (send, receive) = mpsc::channel();
        let wake = ctx.clone();
        let job = Box::new(move || {
            let result = work();
            // The window may have closed while its snapshot was being written.
            let _ = send.send(result);
            wake.request_repaint();
        });
        match self.recovery.starter.unwrap_or(start_thread)(job) {
            Ok(()) => {
                self.recovery.worker = Some(receive);
                true
            }
            Err(_) => {
                self.set_notice(tl!("The recovery worker could not start."));
                false
            }
        }
    }

    pub(crate) fn advance_recovery(&mut self, ctx: &Context) {
        if let Some(store) = self.recovery.page() {
            return self.advance_page_copies(ctx, &store);
        }
        let Some(root) = self.recovery.root() else { return };
        if let Some(worker) = &self.recovery.worker {
            match worker.try_recv() {
                Ok(loaded) => {
                    self.recovery.worker = None;
                    self.recovery_finished(loaded);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.recovery.worker = None;
                    self.set_notice(tl!("The recovery worker stopped before it could finish."));
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        self.advance_keeping();
        self.retry_retirements(ctx);
        self.rescan_when_due(ctx);
        if self.remove_the_kept_versions(ctx, &root) {
            return;
        }
        if self.recovery.scan && self.recovery.worker.is_none() {
            self.recovery.scan = false;
            let sweep = (!self.recovery.listed).then(|| self.recent().now());
            self.recovery_work(ctx, move || Finished::Scan(scan(&root, sweep)));
            return;
        }
        self.write_due_copies(ctx, &root);
    }

    /// Starts the scan that follows a failed one when its time has come, and asks for the frame that finds it so when it has not.
    fn rescan_when_due(&mut self, ctx: &Context) {
        let Some(at) = self.recovery.scan_retry else { return };
        match at.checked_sub(self.clock.now()).filter(|left| !left.is_zero()) {
            Some(left) => ctx.request_repaint_after(left),
            None if self.recovery.worker.is_none() => {
                self.recovery.scan_retry = None;
                self.recovery.scan = true;
            }
            None => {}
        }
    }

    /// A scan failed: it is tried again [`SCAN_RETRY`] later, up to [`SCAN_TRIES`] scans in all, and the failure of the last is said.
    fn scan_failed(&mut self, error: &str) {
        self.recovery.scan_failures = self.recovery.scan_failures.saturating_add(1);
        if self.recovery.scan_failures < SCAN_TRIES {
            self.recovery.scan_retry = Some(self.clock.now().saturating_add(SCAN_RETRY));
        } else {
            // i18n: {error}: the reason, from the system.
            self.set_notice(&tl!("Recovery copies could not be listed: {error}").replace("{error}", &reason(error)));
        }
    }

    fn recovery_finished(&mut self, finished: Finished) {
        match finished {
            Finished::Nothing => {}
            Finished::Scan(Ok(records)) => {
                self.recovery.scan_failures = 0;
                if !self.recovery.listed {
                    self.recovery.offers_open = records.iter().any(|record| record.closed.is_none());
                }
                self.recovery.listed = true;
                self.recovery.offers_open &= !records.is_empty();
                self.recovery.records = records;
            }
            Finished::Scan(Err(error)) => self.scan_failed(&error),
            Finished::Write { slot, version, result } => self.write_finished(slot, version, result),
            Finished::Read { record, result, gone } => match *result {
                Ok((lease, recovered)) => self.open_recovered(record, Some(lease), recovered),
                Err(error) => {
                    // A copy that another window took away while its row was shown: the row goes, and the card with it when it was the last.
                    if gone {
                        self.drop_row(&record.drawing);
                        if !self.recovery.offers_open {
                            self.set_notice(&error);
                        }
                    }
                    self.recovery.error = Some(error);
                }
            },
            Finished::PageRead { record, result } => self.page_copy_read(record, result),
            Finished::Discard { path, result } => match result {
                Ok(()) => self.drop_row(&path),
                Err(error) => self.recovery.error = Some(error),
            },
            Finished::KeptRemoved(result) => {
                if let Err(error) = result {
                    // i18n: {error}: the reason, from the system.
                    self.set_notice(&tl!("A kept version could not be removed: {error}").replace("{error}", &error));
                    self.recovery.error = Some(error);
                }
                self.recovery.scan = true;
            }
        }
    }

    /// Takes the row of the copy `drawing` off the list. The card closes when nothing is left to show; it is never opened from here, as Later may have closed it while the copy went.
    fn drop_row(&mut self, drawing: &Path) {
        self.recovery.records.retain(|record| record.drawing != drawing);
        if self.recovery.records.is_empty() {
            self.recovery.offers_open = false;
        }
    }
}

/// Runs `job` on a thread of its own.
fn start_thread(job: Box<dyn FnOnce() + Send>) -> io::Result<()> {
    crate::host::file_thread::spawn("diacraft-recovery", job)
}

/// The list of the copies in the store, after the versions that are too old or too many have gone when `sweep` says the time.
fn scan(root: &Path, sweep: Option<jiff::Timestamp>) -> Result<Vec<Record>, String> {
    if let Some(now) = sweep
        && let Err(why) = store::sweep_kept(root, now, None)
    {
        log::warn!("the kept versions could not be swept: {why}");
    }
    store::list(root).map_err(|why| why.to_string())
}

/// What a press of Discard does, on the worker: a copy that is gone already is discarded.
fn discard_copy(root: &Path, record: Record) -> Finished {
    let allowed = allow_entry(&record.drawing, Access::Write).map_err(|refusal| refusal.to_string());
    let result = allowed.and_then(|_| store::discard(root, &record).map_err(|why| why.to_string()));
    Finished::Discard { path: record.drawing, result }
}

/// What a press of Open does, on the worker: takes the copy's lease and reads it, and says when the copy was no longer there.
fn open_copy(root: &Path, record: Record) -> Finished {
    let result = diacraft_engine::guard::catch_panic(|| {
        let lock = store::lease(root, &record).map_err(|why| why.to_string())?;
        let drawing = diacraft_engine::recovery::read(&record.drawing)?;
        Ok((lock, drawing))
    })
    .unwrap_or_else(Err);
    let gone = result.is_err() && store::is_gone(&record);
    Finished::Read { record, result: Box::new(result), gone }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/recovery/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/recovery/seams.rs"]
mod seams;
