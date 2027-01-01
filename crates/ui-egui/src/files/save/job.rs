//! A save made beside the window's thread: the window begins it, a thread makes the file and writes it, and the window takes it in when it has ended (`docs/architecture.md`, "A save in three calls").
//!
//! **Each open drawing has a save of its own.** While it runs, that drawing takes no changes (`job/lock.rs`) and its card stands over it (`job/card.rs`). The other drawings are worked on as ever, and
//! the save is taken in where its drawing stands then, in front or behind. What would cut a save short waits for its end (`job/waiting.rs`), as the window's own end does (`job/at_exit.rs`).
//!
//! **The frame that starts a save waits a moment for it** ([`FIRST_WAIT`]), so that a small one ends in the frame it began in and nothing on the screen moves. In the browser, which has no thread to
//! give, a save is its command, run at once.

mod ask;

// A page in a browser is told of no end that it could wait at.
#[cfg(not(target_arch = "wasm32"))]
mod at_exit;
mod card;
mod lock;
mod program;
mod telling;
mod waiting;

pub(crate) use lock::{runs_beside_a_save, save_under_way};

use std::collections::VecDeque;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use diacraft_engine::{EngineError, MadeSave, Result, SaveJob, said, shown};
use egui::Context;
use serde_json::Value;

use ask::{Ask, Asker};
use telling::Untold;
use waiting::Waiting;

use super::beside::drawing_is_gone;
use crate::app::DiacraftApp;
use crate::canvas::preview_worker::PreviewHold;
use crate::files::file_open::name_of;
use crate::state::drawings::{DrawingId, ParkedDrawing};

/// How long the frame that starts a save waits for it: a person does not notice it, and the save of an ordinary drawing is over by then.
const FIRST_WAIT: Duration = Duration::from_millis(100);

/// How often the window looks again at a save under way, if its thread has not woken it.
const POLL: Duration = Duration::from_millis(250);

/// The name of the threads.
const THREAD: &str = "diacraft-save";

/// The most characters of a drawing's name that are shown.
const NAME_SHOWN: usize = 64;

/// What the window keeps of the saves it makes.
#[derive(Default)]
pub(crate) struct Saves {
    /// At most one for each drawing.
    running: Vec<SavingNow>,
    /// The saves that wait for the end of another of their drawing, in the order they were asked for.
    queued: VecDeque<Queued>,
    /// The saves of drawings behind that were refused, until their drawing is in front.
    untold: Vec<Untold>,
    /// Held while the file of a save is made: the files of two large drawings are not made at the same time. Writing one is not held, so that a disk that hangs holds back its own save only.
    making: Arc<Mutex<()>>,
    /// A test's gate in front of the threads (`job/seams.rs`).
    hold: Option<Arc<PreviewHold>>,
    /// How long a window that ends waits, where a test says so.
    #[cfg(not(target_arch = "wasm32"))]
    exit_wait: Option<Duration>,
}

/// A save under way.
struct SavingNow {
    drawing: DrawingId,
    ask: Ask,
    /// When it began, by the window's clock.
    started: Duration,
    rx: Receiver<Result<MadeSave>>,
    /// What goes on when it has worked.
    then: Option<Waiting>,
}

/// A save that waits for the end of another of its drawing.
struct Queued {
    drawing: DrawingId,
    ask: Ask,
    then: Option<Waiting>,
}

impl DiacraftApp {
    /// Whether a save is under way or waits for one, of any drawing.
    pub fn saving_now(&self) -> bool {
        !self.saving.saves.running.is_empty() || !self.saving.saves.queued.is_empty()
    }

    /// The name of the file of the save that began first, of those under way.
    pub(super) fn name_being_saved(&self) -> Option<&str> {
        let saves = &self.saving.saves;
        saves.running.iter().map(|save| &save.ask).chain(saves.queued.iter().map(|queued| &queued.ask)).next().map(|ask| ask.name.as_str())
    }

    /// Whether a save of the drawing `id` is under way.
    pub(crate) fn is_saving(&self, id: DrawingId) -> bool {
        self.saving.saves.running.iter().any(|save| save.drawing == id)
    }

    /// Whether the drawing in the window's fields is being saved: it takes no changes until the save has ended.
    pub(crate) fn is_saving_this_drawing(&self) -> bool {
        self.drawings.held().is_some_and(|id| self.is_saving(id))
    }

    /// Runs the save `command` of the drawing in front for the person. What waits on it (`saving.after`) goes on when it has worked.
    pub(super) fn save_for_person(&mut self, ctx: &Context, command: &'static str, params: Value) {
        if self.has_file_host() {
            match self.execute(command, &params) {
                Ok(done) => self.after_save(ctx, &done),
                Err(error) => self.tell_refusal(ctx, &params, error),
            }
            return;
        }
        let Some(drawing) = self.drawings.front() else { return };
        let then = self.take_what_waits();
        let name = self.name_of_save(drawing, &params);
        self.start_save(ctx, drawing, Ask::new(command, params, name, Asker::Person), then);
    }

    /// The name of the file that a save of `drawing` with `params` writes, as far as it is shown.
    fn name_of_save(&self, drawing: DrawingId, params: &Value) -> String {
        if let Some(path) = params.get("path").and_then(Value::as_str) {
            return name_of(Path::new(path));
        }
        shown(&self.drawings.parked(drawing).map_or_else(|| self.drawing_name(), ParkedDrawing::name), NAME_SHOWN)
    }

    /// Begins the save `ask` of the drawing `drawing`, wherever it stands. One of a drawing that is being saved waits for that save.
    fn start_save(&mut self, ctx: &Context, drawing: DrawingId, ask: Ask, then: Option<Waiting>) {
        if self.is_saving(drawing) {
            self.saving.saves.queued.push_back(Queued { drawing, ask, then });
            return;
        }
        // What an earlier save of it would still have to tell is over with this one.
        self.saving.saves.untold.retain(|untold| untold.drawing != drawing);
        if !self.is_open(drawing) {
            // It was closed while its save waited.
            self.conclude(ctx, drawing, ask, then, |_, ask| Err(not_open(ask.command)));
            return;
        }
        match self.where_it_stands(drawing, |app| app.begin_save(ask.command, &ask.params)) {
            Some(Ok(job)) => self.run_beside(ctx, drawing, job, ask, then),
            Some(Err(error)) => self.conclude(ctx, drawing, ask, then, |app, ask| app.refused_save(ask, error)),
            None => self.conclude(ctx, drawing, ask, then, |_, ask| Err(not_open(ask.command))),
        }
    }

    /// Has a thread make the file of `job` and write it. This frame waits for it a moment, and takes in one that has ended by then.
    fn run_beside(&mut self, ctx: &Context, drawing: DrawingId, job: SaveJob, ask: Ask, then: Option<Waiting>) {
        let (making, hold, command) = (Arc::clone(&self.saving.saves.making), self.saving.saves.hold.clone(), ask.command);
        if hold.is_none() && crate::test_support::saves::run_in_the_frame() {
            self.take_in_save(ctx, drawing, ask, then, made_and_written(job, &making));
            return;
        }
        let first_wait = if hold.is_some() { Duration::ZERO } else { FIRST_WAIT };
        let started = self.clock.now();
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let begun = self.run_in_background(THREAD, move || {
            if let Some(hold) = hold {
                hold.wait_open();
            }
            // The window may have ended meanwhile: there is nobody to tell then.
            let _ = tx.send(made_and_written(job, &making));
            wake.request_repaint();
        });
        if begun.is_err() {
            // No thread can be had: the window's own does all of it, as the command.
            self.conclude(ctx, drawing, ask, then, |app, ask| app.execute(ask.command, &ask.params));
            return;
        }
        match rx.recv_timeout(first_wait) {
            Ok(made) => self.take_in_save(ctx, drawing, ask, then, made),
            Err(RecvTimeoutError::Disconnected) => self.take_in_save(ctx, drawing, ask, then, Err(stopped(command))),
            Err(RecvTimeoutError::Timeout) => {
                self.saving.saves.running.push(SavingNow { drawing, ask, started, rx, then });
                if self.is_saving_this_drawing() {
                    // What the pointer had begun would change the drawing when it is let go.
                    self.ui.edit.call_off_drag();
                }
                ctx.request_repaint();
            }
        }
    }

    /// Takes in the saves that have ended, begins those that waited for them, and tells what waited for its drawing to come to the front. Runs before every frame.
    pub(super) fn advance_saves(&mut self, ctx: &Context) {
        let mut at = 0;
        while let Some(save) = self.saving.saves.running.get(at) {
            let made = match save.rx.try_recv() {
                Ok(made) => made,
                Err(TryRecvError::Disconnected) => Err(stopped(save.ask.command)),
                Err(TryRecvError::Empty) => {
                    at += 1;
                    continue;
                }
            };
            let SavingNow { drawing, ask, then, .. } = self.saving.saves.running.remove(at);
            self.take_in_save(ctx, drawing, ask, then, made);
            ctx.request_repaint();
        }
        self.start_queued_saves(ctx);
        self.tell_untold(ctx);
        if self.saving_now() {
            ctx.request_repaint_after(POLL);
        }
    }

    /// Begins the saves whose drawing is not being saved any more.
    fn start_queued_saves(&mut self, ctx: &Context) {
        while let Some(at) = self.saving.saves.queued.iter().position(|queued| !self.is_saving(queued.drawing)) {
            let Some(Queued { drawing, ask, then }) = self.saving.saves.queued.remove(at) else { return };
            ask.scope.clone().run_beneath(|| self.start_save(ctx, drawing, ask, then));
        }
    }

    /// The save has ended with `made`: its drawing takes it in.
    fn take_in_save(&mut self, ctx: &Context, drawing: DrawingId, ask: Ask, then: Option<Waiting>, made: Result<MadeSave>) {
        self.conclude(ctx, drawing, ask, then, |app, ask| match made {
            Ok(made) => app.finish_made(made),
            Err(error) => app.refused_save(ask, error),
        });
    }

    /// Ends the save `ask` with `finish`, run where the drawing stands, which gives the answer of the command. Whoever asked is told, and `then` goes on when the save has worked.
    fn conclude(
        &mut self,
        ctx: &Context,
        drawing: DrawingId,
        ask: Ask,
        then: Option<Waiting>,
        finish: impl FnOnce(&mut DiacraftApp, &Ask) -> Result<Value>,
    ) {
        // What waits on another save, one that the person has yet to choose a file for, does not go on with this one.
        let others = self.take_what_waits();
        let (is_behind, by_person) = (self.drawings.parked(drawing).is_some(), ask.is_of_the_person());
        let mut said = None;
        let result = self.where_it_stands(drawing, |app| {
            let result = finish(app, &ask);
            if let Ok(done) = &result
                && by_person
                && !drawing_is_gone(done)
            {
                app.after_save(ctx, done);
            }
            // The words about a drawing that is not on view would not be shown. The person who saved it is told all the same.
            said = app.notice.take().filter(|_| by_person || !is_behind);
            result
        });
        if said.is_some() {
            self.notice = said;
        }
        self.keep_what_waits(others);
        let result = result.unwrap_or_else(|| Err(not_open(ask.command)));
        self.tell_the_end(ctx, drawing, ask, then, result);
    }

    /// The save `ask` was refused: what follows a refusal of the command. → the refusal.
    fn refused_save(&mut self, ask: &Ask, error: EngineError) -> Result<Value> {
        let result = Err(error);
        self.after_command(ask.command, &ask.params, &result);
        result
    }

    /// Whether the drawing `id` is open, in front or behind.
    fn is_open(&self, id: DrawingId) -> bool {
        self.drawings.front() == Some(id) || self.drawings.parked(id).is_some()
    }

    /// Runs `f` with the drawing `id` in the window's fields, where it is behind, and else in front: the engine says of a save whose drawing is not open any more that it is gone. `None`, and `f`
    /// is not run, while another drawing is worked on.
    fn where_it_stands<T>(&mut self, id: DrawingId, f: impl FnOnce(&mut DiacraftApp) -> T) -> Option<T> {
        if self.drawings.parked(id).is_some() { self.work_behind(id, false, f) } else { Some(f(self)) }
    }
}

/// Makes the file of `job`, one at a time, and writes it.
fn made_and_written(job: SaveJob, making: &Mutex<()>) -> Result<MadeSave> {
    let mut made = {
        let _one_at_a_time = making.lock().unwrap_or_else(PoisonError::into_inner);
        job.make()?
    };
    made.write()?;
    Ok(made)
}

/// The error of a save whose thread ended without an answer.
fn stopped(command: &str) -> EngineError {
    EngineError::Internal { cmd: command.to_owned(), msg: "the save stopped without an answer".to_owned() }
}

/// The refusal of a save whose drawing was closed before it began.
fn not_open(command: &str) -> EngineError {
    EngineError::Disabled { cmd: command.to_owned(), reason: said!("the drawing is not open any more").to_owned() }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/save/job/seams.rs"]
mod seams;
