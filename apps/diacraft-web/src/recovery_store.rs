//! The recovery copies of the browser version, in the browser's own database: the [`RecoveryStore`] of the window over a [`PageDatabase`] and a [`PageSide`].
//!
//! A copy is two records of one id ([`StoredCopy`]), written in one change. A page holds each of its copies by a lock of the browser with the copy's id as its name, which the browser lets go of when
//! the page ends, however it ends. The database and the locks answer later, and nothing here waits: each call begins a [`Job`], and [`PageRecovery::advance`] takes the jobs on as far as the answers
//! that have come let them. The sizes, the ages and what goes first are in `limits.rs`. What touches the browser is in `web.rs` (`wasm32` only), so the rest is tested everywhere.

#[cfg(target_arch = "wasm32")]
pub(crate) mod web;

mod again;
mod beat;
mod claims;
mod desk;
mod gone;
mod ids;
mod job;
mod limits;
mod list_job;
mod look;
mod own_copy;
mod page_side;
mod read_job;
mod removal;
mod stored_copy;
mod write_job;

pub use gone::{GONE_KEY, Gone, MOST_GONE};
pub use ids::{is_id, new_id};
pub use limits::{BEAT_MS, HELD_FOR_MS, KEPT_FOR_MS, MOST_BYTES, MOST_COPIES, MOST_TOTAL, is_held_by_time, is_old, make_room};
pub use page_side::PageSide;
pub use stored_copy::StoredCopy;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};

use diacraft_ui_egui::{Kept, RecoveryStore, StoreRefusal};

use crate::browser_store::PageDatabase;
use crate::prefs::Storage;
use again::Again;
use beat::Beat;
use claims::Claims;
use desk::Desk;
use job::Job;
use list_job::ListJob;
use look::Look;
use own_copy::OwnCopy;
use read_job::ReadJob;
use removal::Removal;
use write_job::WriteJob;

/// Why a copy is not opened or discarded: another page holds it.
const IS_OPEN_ELSEWHERE: &str = "This drawing is open in another tab.";

/// Why a copy is not opened: it went after the list was made.
const IS_GONE: &str = "This recovery copy is no longer there.";

/// Why a call failed whose channel ended.
const NO_ANSWER: &str = "the browser gave no answer";

/// The recovery copies of one page, in the browser's database.
pub struct PageRecovery {
    database: Arc<dyn PageDatabase>,
    page: Arc<dyn PageSide>,
    gone: Gone,
    leaving: AtomicBool,
    closing: AtomicBool,
    state: Mutex<State>,
}

/// What the page holds and waits for.
#[derive(Default)]
struct State {
    /// What was asked, in its order.
    jobs: Vec<Job>,
    own: BTreeMap<String, OwnCopy>,
    renamed: BTreeMap<String, String>,
}

/// How far a job went in one step.
enum Progress {
    /// An answer is still to come.
    Waits,
    Moved,
    Over,
}

impl PageRecovery {
    /// The store over `database`, with the locks and the clock of `page`. What is not to be offered again is noted in `storage`.
    pub fn new(database: Arc<dyn PageDatabase>, page: Arc<dyn PageSide>, storage: Arc<dyn Storage>) -> PageRecovery {
        PageRecovery {
            database,
            page,
            gone: Gone::new(storage),
            leaving: AtomicBool::new(false),
            closing: AtomicBool::new(false),
            state: Mutex::default(),
        }
    }

    /// Goes on with what was asked, as far as the browser has answered. The page calls this when an answer has come.
    pub fn advance(&self) {
        self.work(|_, _| {});
    }

    /// The page is being hidden or left, or is back. A copy on its way is written at once from now on: the page may end at any moment.
    pub fn leave(&self, on: bool) {
        self.leaving.store(on, Ordering::SeqCst);
        if on {
            self.advance();
        }
    }

    /// Sets whether the page is inside its browser's `beforeunload` step, which ends what is typed before the copies are written.
    pub fn set_closing(&self, on: bool) {
        self.closing.store(on, Ordering::SeqCst);
    }

    /// Writes the times of this page's copies anew, in a browser that has no locks. The page calls this every [`BEAT_MS`].
    pub fn beat(&self) {
        self.work(|desk, _| {
            if !desk.page.has_locks() && !desk.own.is_empty() {
                desk.begun.push(Job::Beat(Beat::begin(desk)));
            }
        });
    }

    /// The browser had put the page aside and shows it again: its copies may be free, or another page's.
    pub fn is_back(&self) {
        self.work(|desk, _| {
            if desk.own.is_empty() {
                return;
            }
            let job = if desk.page.has_locks() { Job::Again(Again::begin(desk)) } else { Job::Beat(Beat::begin(desk)) };
            desk.begun.push(job);
        });
    }

    /// Does `ask` with the jobs there are, and takes every job on as far as the answers let it. **A store at work is left alone**: the browser may answer inside a call, and that call's own turn
    /// finds the answer.
    fn work(&self, ask: impl FnOnce(&mut Desk<'_>, &mut Vec<Job>)) {
        let Some(mut held) = self.state() else { return };
        let State { jobs, own, renamed } = &mut *held;
        let leaving = self.leaving.load(Ordering::SeqCst);
        let mut desk = Desk { database: &*self.database, page: &*self.page, gone: &self.gone, own, renamed, leaving, begun: Vec::new() };
        ask(&mut desk, jobs);
        jobs.append(&mut desk.begun);
        // Every job has a few steps only, so this ends.
        let mut moved = true;
        while moved {
            moved = false;
            jobs.retain_mut(|job| match job.step(&mut desk) {
                Progress::Waits => true,
                Progress::Moved => {
                    moved = true;
                    true
                }
                Progress::Over => false,
            });
            moved |= !desk.begun.is_empty();
            jobs.append(&mut desk.begun);
        }
    }

    fn state(&self) -> Option<MutexGuard<'_, State>> {
        match self.state.try_lock() {
            Ok(state) => Some(state),
            // A panic while the state was held left it whole enough: a job that is lost reads as an ended channel.
            Err(TryLockError::Poisoned(state)) => Some(state.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }
}

impl RecoveryStore for PageRecovery {
    fn list(&self) -> Receiver<Result<Vec<Kept>, String>> {
        let (sender, receiver) = channel();
        self.work(|desk, _| desk.begun.push(Job::List(ListJob::begin(desk, sender))));
        receiver
    }

    fn new_id(&self) -> String {
        new_id(self.page.now(), self.page.random())
    }

    fn prepare(&self) {
        self.database.prepare();
    }

    fn write(&self, id: &str, info: &str, bytes: Vec<u8>) -> Receiver<Result<(), StoreRefusal>> {
        let (sender, receiver) = channel();
        let length = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        if length > MOST_BYTES {
            send(&sender, Err(StoreRefusal::Failed("a recovery copy holds a drawing of at most 64 MiB".to_owned())));
            return receiver;
        }
        self.work(|desk, _| {
            let id = desk.key(id);
            if !desk.own.contains_key(&id) {
                // Nobody else knows a new id, so its lock is free: the write need not wait for the answer.
                drop(desk.page.claim(&id));
                desk.own.insert(id.clone(), OwnCopy::default());
            }
            let copy = StoredCopy { id, info: info.to_owned(), length, ..StoredCopy::default() };
            desk.begun.push(Job::Write(WriteJob::begin(copy, bytes, sender)));
        });
        receiver
    }

    fn read(&self, id: &str) -> Receiver<Result<Vec<u8>, String>> {
        let (sender, receiver) = channel();
        self.work(|desk, _| desk.begun.push(Job::Read(ReadJob::begin(desk, desk.key(id), sender))));
        receiver
    }

    fn release(&self, id: &str) {
        self.work(|desk, _| {
            let id = desk.key(id);
            let Some(own) = desk.own.remove(&id) else { return };
            if let Some(before) = own.before.filter(|_| !desk.page.has_locks()) {
                // Its time was the lock. The next list has the copy again if this fails too, three minutes later.
                drop(desk.database.change(vec![own.stored(&id, before).put_details()]));
            }
            desk.page.release(&id);
            desk.show_newest();
        });
    }

    fn discard(&self, id: &str) -> Receiver<Result<(), String>> {
        let (sender, receiver) = channel();
        self.work(|desk, jobs| {
            let id = desk.key(id);
            jobs.retain(|job| !matches!(job, Job::Write(write) if write.is_dropped(desk, &id)));
            let removal = if desk.own.remove(&id).is_some() {
                desk.show_newest();
                Removal::own(desk, id, sender)
            } else {
                Removal::listed(desk, id, sender)
            };
            desk.begun.push(Job::Remove(removal));
        });
        receiver
    }

    fn retire(&self, id: &str) {
        self.work(|desk, _| desk.gone.add(&desk.key(id)));
    }

    fn leaving(&self) -> bool {
        self.leaving.load(Ordering::SeqCst)
    }

    fn closing(&self) -> bool {
        self.closing.load(Ordering::SeqCst)
    }
}

/// The answer on `answer`: `None` while it is still to come, and `ended` for a channel that ended without one.
fn poll<T>(answer: &Receiver<T>, ended: impl FnOnce() -> T) -> Option<T> {
    match answer.try_recv() {
        Ok(answer) => Some(answer),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(ended()),
    }
}

fn send<T>(sender: &Sender<T>, answer: T) {
    // The window may have gone, or have no more use for the answer.
    let _ = sender.send(answer);
}

/// What `refusal` says where the window takes words.
fn words_of(refusal: StoreRefusal) -> String {
    match refusal {
        StoreRefusal::Full => "this browser has no room left".to_owned(),
        StoreRefusal::Forbidden => "this browser keeps no data for this page".to_owned(),
        StoreRefusal::Failed(why) => why,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-web/src/recovery_store/tests.rs"]
mod tests;
