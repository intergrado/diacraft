//! The copies that go on threads of their own while the window goes on: each is marked retired, then taken away, and a window that closes waits for those it began.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use egui::Context;

use super::store::{LOCK_WAIT, Slot};
use super::{Deadline, Retirement, Running, Starter};

/// The copies that go on threads of their own, counted: the disk is waited for there, and not in a frame. From the moment one is given here it is no copy of the window any more, and it is
/// marked before anything of it is taken away.
#[derive(Default)]
pub(super) struct Cleaning {
    running: Arc<AtomicUsize>,
    /// The copies on their way, each as long as its job lives.
    leaving: Vec<Weak<Leaving>>,
    /// The copies that could not be marked, each with the reason, until the window tries them again.
    failed: Arc<Mutex<Vec<(Retirement, String)>>>,
    /// How a job is started: `None` is [`start_thread`].
    pub(super) starter: Option<Starter>,
}

/// A copy on its way off the disk, as its job and a window that closes both see it.
struct Leaving {
    folder: PathBuf,
    /// Whether the marker is on the disk. Whoever writes the marker holds this, and nothing of the copy is taken away before it is true.
    marked: Mutex<bool>,
}

impl Cleaning {
    /// Marks `copy` retired and takes it away, on a thread of its own. `wake` is asked for a frame when it could not be marked.
    pub(super) fn start(&mut self, copy: Retirement, wake: Option<Context>) {
        self.leaving.retain(|leaving| leaving.strong_count() > 0);
        let leaving = Arc::new(Leaving { folder: copy.folder().to_path_buf(), marked: Mutex::new(false) });
        self.leaving.push(Arc::downgrade(&leaving));
        self.running.fetch_add(1, Ordering::AcqRel);
        let running = Running(Arc::clone(&self.running));
        let (failed, wake_now) = (Arc::clone(&self.failed), wake.clone());
        // A job that does not start is dropped with what it holds: the copy is reached through a place that the window keeps a hold of, so that it is tried again.
        let handed = Arc::new(Mutex::new(Some(copy)));
        let taken = Arc::clone(&handed);
        let job = Box::new(move || {
            let _running = running;
            let Some(copy) = locked(&taken).take() else { return };
            if let Err(why) = mark(&leaving) {
                locked(&failed).push((copy, why.to_string()));
                if let Some(ctx) = wake {
                    ctx.request_repaint();
                }
            } else if let Err(why) = copy.take_away(LOCK_WAIT) {
                // The marker is on the disk: the next start finishes this.
                log::warn!("recovery cleanup deferred: {why}");
            }
        });
        if let Err(why) = self.starter.unwrap_or(start_thread)(job)
            && let Some(copy) = locked(&handed).take()
        {
            locked(&self.failed).push((copy, why.to_string()));
            if let Some(ctx) = wake_now {
                ctx.request_repaint();
            }
        }
    }

    /// Why the first of the copies that wait to be tried again could not be marked. `None` when none waits.
    pub(super) fn failure(&self) -> Option<String> {
        locked(&self.failed).first().map(|(_, why)| why.clone())
    }

    /// Takes the copies that could not be marked, to be tried again.
    pub(super) fn take_failed(&mut self) -> Vec<Retirement> {
        locked(&self.failed).drain(..).map(|(copy, _)| copy).collect()
    }

    /// Sees that every copy on its way is marked when this returns, for a window that closes: its threads may end with it.
    pub(super) fn mark_all(&self, until: Deadline) {
        for leaving in self.leaving.iter().filter_map(Weak::upgrade) {
            let mut marked = locked(&leaving.marked);
            *marked = *marked || super::exit::mark(&leaving.folder, until);
        }
    }

    /// Waits until no removal runs, or until `until`: whether none runs.
    pub(super) fn wait(&self, until: Deadline) -> bool {
        while self.running.load(Ordering::Acquire) > 0 {
            if !until.pause() {
                return false;
            }
        }
        true
    }
}

/// Writes the marker of a copy on its way, unless a window that closes has written it.
fn mark(leaving: &Leaving) -> std::io::Result<()> {
    let mut marked = locked(&leaving.marked);
    if !*marked {
        Slot::retire(&leaving.folder)?;
        *marked = true;
    }
    Ok(())
}

/// Runs `job` on a thread of its own.
fn start_thread(job: Box<dyn FnOnce() + Send>) -> std::io::Result<()> {
    std::thread::Builder::new().name("diacraft-recovery-cleanup".to_owned()).spawn(job).map(drop)
}

fn locked<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/cleaning/tests.rs"]
mod tests;
