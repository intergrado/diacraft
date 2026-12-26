//! The stencil files a person chose that are read beside the window's thread: one at a time, the others waiting in the order chosen.
//!
//! A session made for the read runs `stencil.open` and its model comes back; the window takes it without reading the file again (`stencil_files.rs`). The title list has a row for each
//! file until it is open, and Close on the row drops it (`shapes_window/titles.rs`).

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::stencil::OpenedStencil;
use diacraft_engine::{EngineError, Result, Session, guard};
use diacraft_i18n::{reason, tl};
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;

/// The name of a thread that reads a stencil.
const THREAD: &str = "diacraft-stencil";

/// The most choices that wait behind the one that is read.
pub(crate) const MOST_WAITING: usize = 16;

/// The most threads reading stencil files that may be alive at once: the thread of a closed row cannot be stopped, only left.
const MOST_ALIVE: usize = 4;

/// How often the window looks again at a reading thread if the thread has not woken it.
const POLL: Duration = Duration::from_millis(250);

/// The stencil files a person chose: one being read, those that wait behind it, and the threads of closed ones that are still at work.
#[derive(Default)]
pub(crate) struct StencilReads {
    waiting: VecDeque<Choice>,
    running: Option<(Choice, Receiver<Read>)>,
    closed: Vec<Receiver<Read>>,
    /// The number of the last row given.
    rows: u32,
}

/// A file a person chose, listed in the title list until it is open.
pub(crate) struct Choice {
    pub(crate) row: u32,
    pub(crate) path: PathBuf,
    /// The scope it was chosen in: the file is taken under it.
    pub(crate) scope: ScopeHandle,
}

/// What runs a read beside the window's thread where a test gives it: it is given the read, and runs it when it likes.
pub(crate) type ReadRunner = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;

/// What a reading thread brings back: the stencil as its session holds it, or the refusal.
pub(crate) type Read = Result<Arc<OpenedStencil>>;

impl StencilReads {
    /// Puts a chosen file behind those that wait → the row it has, the one it had where the same file waits or is read already. `None` when as many wait as may.
    pub(crate) fn choose(&mut self, path: PathBuf, scope: ScopeHandle) -> Option<u32> {
        if let Some(known) = self.chosen().find(|choice| choice.path == path) {
            return Some(known.row);
        }
        if self.waiting.len() >= MOST_WAITING {
            return None;
        }
        self.rows = self.rows.wrapping_add(1);
        self.waiting.push_back(Choice { row: self.rows, path, scope });
        Some(self.rows)
    }

    /// The row of the last file chosen: a file chosen later has a greater one.
    pub(crate) fn last_row(&self) -> u32 {
        self.rows
    }

    /// Takes out the files that were chosen after the one of the row `last` → those, in the order chosen. The file that is being read stays.
    pub(crate) fn split_off_after(&mut self, last: u32) -> StencilReads {
        let first = self.waiting.iter().position(|choice| choice.row > last).unwrap_or(self.waiting.len());
        StencilReads { waiting: self.waiting.split_off(first), rows: self.rows, ..StencilReads::default() }
    }

    /// Puts the files that [`StencilReads::split_off_after`] took out behind those that wait again.
    pub(crate) fn take_back(&mut self, later: StencilReads) {
        self.waiting.extend(later.waiting);
    }

    /// The rows of the title list, in the order they are read: each row's number and the name of its file.
    pub(crate) fn rows(&self) -> Vec<(u32, String)> {
        self.chosen().map(|choice| (choice.row, crate::files::file_open::name_of(&choice.path))).collect()
    }

    /// Whether a chosen file is read now or waits to be.
    pub(crate) fn is_busy(&self) -> bool {
        self.running.is_some() || !self.waiting.is_empty()
    }

    /// Drops the choice of the row `row`: a read that runs is left to end by itself, and what it brings back goes nowhere.
    pub(crate) fn close(&mut self, row: u32) {
        if let Some((_, done)) = self.running.take_if(|(choice, _)| choice.row == row) {
            self.closed.push(done);
        }
        self.waiting.retain(|choice| choice.row != row);
    }

    /// Lets go of the closed reads whose threads have ended.
    pub(crate) fn forget_ended(&mut self) {
        self.closed.retain(|done| matches!(done.try_recv(), Err(TryRecvError::Empty)));
    }

    /// The choice whose read has ended, with what it brought back (a thread that ended without an answer brings a refusal); `None` while none has ended.
    pub(crate) fn answered(&mut self) -> Option<(Choice, Read)> {
        let read = match self.running.as_ref()?.1.try_recv() {
            Ok(read) => read,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(stopped()),
        };
        self.running.take().map(|(choice, _)| (choice, read))
    }

    /// Takes the choice to read now: the first that waits, where no read runs and not too many threads are alive.
    pub(crate) fn take_next(&mut self) -> Option<Choice> {
        if self.running.is_some() || self.closed.len() >= MOST_ALIVE {
            return None;
        }
        self.waiting.pop_front()
    }

    /// The read of `choice` runs, and answers on `done`.
    pub(crate) fn began(&mut self, choice: Choice, done: Receiver<Read>) {
        self.running = Some((choice, done));
    }

    fn chosen(&self) -> impl Iterator<Item = &Choice> {
        self.running.iter().map(|(choice, _)| choice).chain(&self.waiting)
    }
}

impl DiacraftApp {
    /// Whether a stencil file a person chose is being read or waits to be: until it is false, that stencil is not open.
    pub fn reading_stencils(&self) -> bool {
        self.ui.stencils.reads.is_busy()
    }

    /// Takes the stencil whose read has ended, and starts the read of the next. Runs before every frame.
    pub(crate) fn advance_stencil_reads(&mut self, ctx: &Context) {
        self.ui.stencils.reads.forget_ended();
        self.take_ended_stencil_read(ctx);
        self.start_next_stencil_read(ctx);
        // A read that has answered by the time it was started is taken in the same frame.
        self.take_ended_stencil_read(ctx);
        if self.ui.stencils.reads.is_busy() {
            ctx.request_repaint_after(POLL);
        }
    }

    /// Runs `read` beside the window's thread: on a thread of its own, or by what a test gave, under the automation roots in force where it is asked for.
    pub(crate) fn run_read(&mut self, read: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
        let Some(run) = self.ui.stencils.runner.clone() else { return self.run_in_background(THREAD, read) };
        let scope = ScopeHandle::capture();
        run(Box::new(move || scope.run(read)));
        Ok(())
    }

    /// Takes the stencil whose read has ended. **A drawing that is being read** takes the stencils that were open when its read began, so the stencil waits for it, and goes into the new drawing.
    fn take_ended_stencil_read(&mut self, ctx: &Context) {
        if self.opening_now().is_none()
            && let Some((choice, read)) = self.ui.stencils.reads.answered()
        {
            self.take_read_stencil(&choice, read);
            ctx.request_repaint();
        }
    }

    fn start_next_stencil_read(&mut self, ctx: &Context) {
        // A stencil read that begins while a drawing is being read has only the little room beside it, and a large stencil would be refused: it begins when the drawing is done.
        if self.opening_now().is_some() {
            return;
        }
        let Some(choice) = self.ui.stencils.reads.take_next() else { return };
        let Some(path) = choice.path.to_str().map(str::to_owned) else { return };
        let beside = self.session.for_a_stencil_beside();
        let (tx, done) = channel();
        let wake = ctx.clone();
        let spawned = self.run_read(move || {
            // The row may have been closed meanwhile: there is nobody to tell, and the stencil is dropped here.
            let _ = tx.send(read_stencil(beside, &path));
            wake.request_repaint();
        });
        match spawned {
            Ok(()) => self.ui.stencils.reads.began(choice, done),
            Err(e) => {
                self.set_notice(
                    &tl!("The stencil could not be opened: it could not be read in the background: {why}").replace("{why}", &reason(&e.to_string())),
                );
            }
        }
    }
}

/// The id of the title row of the choice `row`.
pub(crate) fn reading_id(row: u32) -> String {
    format!("reading:{row}")
}

/// The stencil file at `path` as `session`, which is made for it, opens it: only the model is kept, and the memory the read reserved is given back before it is sent. A reading that
/// panics ends as a refusal.
fn read_stencil(mut session: Session, path: &str) -> Read {
    crate::work::count(|w| w.stencil_reads += 1);
    guard::catch_panic(|| {
        let answer = session.execute("stencil.open", &json!({ "path": path }))?;
        let id = answer.get("id").and_then(Value::as_str).unwrap_or_default();
        session.stencils().get(id).cloned().ok_or_else(stopped)
    })
    .unwrap_or_else(|msg| Err(EngineError::Internal { cmd: "stencil.open".to_owned(), msg }))
}

/// The refusal of a read that ended with nothing to give.
fn stopped() -> EngineError {
    EngineError::Failed { cmd: "stencil.open".to_owned(), msg: "the reading stopped without an answer".to_owned() }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/stencil_reads/tests.rs"]
mod tests;
