//! The threads that write the last versions of drawings closed without saving, one drawing after another, and what they say of them. A window that ends waits for them.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use egui::Context;

use super::kept_drawing::KeptDrawing;
use super::store::{self, Deadline};
use super::{Running, Starter};

/// The writes of last versions that run, and the answers of those that ended.
#[derive(Default)]
pub(super) struct Keeping {
    running: Arc<AtomicUsize>,
    /// For each drawing that was written, the words of its failure, or none.
    ended: Arc<Mutex<Vec<Option<String>>>>,
    /// How a job is started: `None` is [`start_thread`].
    pub(super) starter: Option<Starter>,
}

impl Keeping {
    /// Writes the versions of `drawings` on a thread of their own, one after another, each waiting for the store until `until` at most. `wake` is asked for a frame after each.
    /// A thread that does not start leaves the drawings' earlier copies marked, and is the `Err`.
    pub(super) fn start(&mut self, root: PathBuf, drawings: Vec<KeptDrawing>, until: Deadline, wake: Option<Context>) -> io::Result<()> {
        self.running.fetch_add(1, Ordering::AcqRel);
        let running = Running(Arc::clone(&self.running));
        let ended = Arc::clone(&self.ended);
        let handed = Arc::new(Mutex::new(drawings));
        let taken = Arc::clone(&handed);
        let job = Box::new(move || {
            let _running = running;
            for drawing in std::mem::take(&mut *locked(&taken)) {
                let at = drawing.closed();
                let written = drawing.write(&root, until);
                if let Ok(folder) = &written
                    && let Err(why) = store::sweep_kept(&root, at, Some(folder))
                {
                    log::warn!("the kept versions could not be swept: {why}");
                }
                if let Err(words) = &written {
                    log::warn!("{words}");
                }
                locked(&ended).push(written.err());
                if let Some(ctx) = &wake {
                    ctx.request_repaint();
                }
            }
        });
        let started = self.starter.unwrap_or(start_thread)(job);
        if started.is_err() {
            locked(&handed).iter().for_each(KeptDrawing::mark);
        }
        started
    }

    /// Takes what was said of the drawings written since the last call.
    pub(super) fn take_ended(&mut self) -> Vec<Option<String>> {
        std::mem::take(&mut *locked(&self.ended))
    }

    /// Whether something was said that nobody has taken.
    #[cfg_attr(not(any(test, feature = "test-support")), expect(dead_code, reason = "the tests ask, which wait for a write"))]
    pub(super) fn has_ended(&self) -> bool {
        !locked(&self.ended).is_empty()
    }

    /// Whether a write runs.
    pub(super) fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire) > 0
    }

    /// Waits until no write runs, or until `until`: whether none runs.
    pub(super) fn wait(&self, until: Deadline) -> bool {
        while self.is_running() {
            if !until.pause() {
                return false;
            }
        }
        true
    }
}

/// Runs `job` on a thread of its own.
fn start_thread(job: Box<dyn FnOnce() + Send>) -> io::Result<()> {
    crate::host::file_thread::spawn("diacraft-keep-last", job)
}

fn locked<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}
