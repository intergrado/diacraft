//! One tab of the tests' browser: the database and the locks as its page sees them. The locks it holds are free when it ends, in whatever way.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_browser::browser_store::{Form, PageDatabase, Record, Step};
use diacraft_browser::recovery_store::{PageRecovery, PageSide};
use diacraft_ui_egui::StoreRefusal;

use super::origin::Origin;

/// One tab. It does what it is asked at once, and answers at once unless the test holds the answers back.
pub(super) struct Tab {
    origin: Arc<Origin>,
    number: u32,
    /// The answers held back, none while they are given at once.
    held: Mutex<Option<Vec<Held>>>,
    /// The changes that were asked of the database.
    pub(super) changes: AtomicU32,
    /// What the page says of its newest copy.
    pub(super) shown: Mutex<Option<f64>>,
}

/// An answer that is not given yet.
type Held = Box<dyn FnOnce() + Send>;

impl Tab {
    /// A new tab of `origin`, and its page's store of recovery copies. The tab ends when both are dropped.
    pub(super) fn of(origin: &Arc<Origin>) -> (Arc<Tab>, Arc<PageRecovery>) {
        let tab = Arc::new(Tab {
            origin: Arc::clone(origin),
            number: origin.number(),
            held: Mutex::default(),
            changes: AtomicU32::new(0),
            shown: Mutex::default(),
        });
        let store = PageRecovery::new(tab.clone(), tab.clone(), Arc::new(origin.local.clone()));
        (tab, Arc::new(store))
    }

    pub(super) fn hold_answers(&self) {
        self.held.lock().unwrap().get_or_insert_default();
    }

    /// Gives the oldest answer that is held back. → whether there was one.
    pub(super) fn give_one(&self) -> bool {
        let give = self.held.lock().unwrap().as_mut().and_then(|held| (!held.is_empty()).then(|| held.remove(0)));
        give.is_some_and(|give| {
            give();
            true
        })
    }

    /// The browser took the page's locks, as it may for a page that it puts aside.
    pub(super) fn lose_locks(&self) {
        self.origin.locks.lock().unwrap().retain(|_, holder| *holder != self.number);
    }

    /// The locks this tab holds.
    pub(super) fn locks(&self) -> Vec<String> {
        let locks: BTreeMap<String, u32> = self.origin.locks.lock().unwrap().clone();
        locks.into_iter().filter(|(_, holder)| *holder == self.number).map(|(id, _)| id).collect()
    }

    fn answer<T: Send + 'static>(&self, answer: T) -> Receiver<T> {
        let (send, receive) = channel();
        // The store may have no more use for an answer that was held back.
        let give = move || drop(send.send(answer));
        match &mut *self.held.lock().unwrap() {
            Some(held) => held.push(Box::new(give)),
            None => give(),
        }
        receive
    }

    /// Asks for the lock `id`: whether this tab has it now.
    fn take(&self, id: &str) -> bool {
        let mut locks = self.origin.locks.lock().unwrap();
        let is_free = !self.origin.has_locks || !locks.contains_key(id);
        if is_free && self.origin.has_locks {
            locks.insert(id.to_owned(), self.number);
        }
        is_free
    }

    fn asked<T: Send + 'static>(&self, answer: impl FnOnce() -> Receiver<Result<T, StoreRefusal>>) -> Receiver<Result<T, StoreRefusal>> {
        let forbidden = self.origin.is_forbidden.load(Ordering::SeqCst);
        self.answer(if forbidden { Err(StoreRefusal::Forbidden) } else { answer().try_recv().unwrap() })
    }
}

impl PageDatabase for Tab {
    fn prepare(&self) {
        self.origin.is_made.store(true, Ordering::SeqCst);
    }

    fn change(&self, steps: Vec<Step>) -> Receiver<Result<(), StoreRefusal>> {
        self.changes.fetch_add(1, Ordering::SeqCst);
        self.origin.is_made.store(true, Ordering::SeqCst);
        self.asked(|| self.origin.database.change(steps))
    }

    fn read(&self, store: &'static str, key: &str, form: Form) -> Receiver<Result<Option<Record>, StoreRefusal>> {
        self.asked(|| self.origin.database.read(store, key, form))
    }

    fn list(&self, store: &'static str, most: usize, form: Form) -> Receiver<Result<Vec<(String, Record)>, StoreRefusal>> {
        self.asked(|| self.origin.database.list(store, most, form))
    }
}

impl PageSide for Tab {
    fn now(&self) -> f64 {
        self.origin.now()
    }

    fn random(&self) -> u64 {
        u64::from(self.origin.number())
    }

    fn has_locks(&self) -> bool {
        self.origin.has_locks
    }

    fn held(&self) -> Receiver<Result<Vec<String>, String>> {
        let names = self.origin.locks.lock().unwrap().keys().cloned().collect();
        self.answer(Ok(names))
    }

    fn claim(&self, id: &str) -> Receiver<bool> {
        self.answer(self.take(id))
    }

    fn release(&self, id: &str) {
        self.origin.locks.lock().unwrap().retain(|name, holder| name != id || *holder != self.number);
    }

    fn claim_again(&self, ids: Vec<String>) -> Receiver<Vec<String>> {
        let own = self.locks();
        self.answer(ids.into_iter().filter(|id| !own.contains(id) && !self.take(id)).collect())
    }

    fn show_copy(&self, written: Option<f64>) {
        *self.shown.lock().unwrap() = written;
    }
}

impl Drop for Tab {
    fn drop(&mut self) {
        self.lose_locks();
    }
}
