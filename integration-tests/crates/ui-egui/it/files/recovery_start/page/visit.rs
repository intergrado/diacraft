//! One visit of the tests' browser: the store its page gives the window. What it holds is free again when it ends, in whatever way.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diacraft_ui_egui::clock::Clock;
use diacraft_ui_egui::{Kept, RecoveryStore, StoreRefusal};

use super::storage::Storage;

/// One visit of a page, whose copies are in a [`Storage`]. It does what it is asked at once, and answers at once unless the test holds the answers back.
pub(super) struct Visit {
    storage: Arc<Storage>,
    number: u32,
    clock: Clock,
    leaving: AtomicBool,
    closing: AtomicBool,
    /// How often the window asked for the list.
    pub(super) lists: AtomicU32,
    /// The window said that a write will come.
    pub(super) is_prepared: AtomicBool,
    /// How far the window's clock goes while a copy is made.
    cost: Mutex<Duration>,
    /// The answers held back, none while they are given at once.
    held: Mutex<Option<Vec<Held>>>,
}

/// An answer that is not given yet.
type Held = Box<dyn FnOnce() + Send>;

impl Visit {
    pub(super) fn of(storage: &Arc<Storage>) -> Arc<Visit> {
        Arc::new(Visit {
            storage: Arc::clone(storage),
            number: storage.number(),
            clock: Clock::manual(),
            leaving: AtomicBool::new(false),
            closing: AtomicBool::new(false),
            lists: AtomicU32::new(0),
            is_prepared: AtomicBool::new(false),
            cost: Mutex::default(),
            held: Mutex::default(),
        })
    }

    /// The clock of the visit's window.
    pub(super) fn clock(&self) -> Clock {
        self.clock.clone()
    }

    /// The page is hidden or left, or is back.
    pub(super) fn leave(&self, on: bool) {
        self.leaving.store(on, Ordering::SeqCst);
    }

    /// The page is inside the browser's `beforeunload` step, which ends what is typed, or that step has ended.
    pub(super) fn set_closing(&self, on: bool) {
        self.closing.store(on, Ordering::SeqCst);
    }

    /// Making a copy takes `cost` from now on.
    pub(super) fn takes(&self, cost: Duration) {
        *self.cost.lock().unwrap() = cost;
    }

    pub(super) fn hold_answers(&self) {
        self.held.lock().unwrap().get_or_insert_default();
    }

    /// Gives the answers that were held back, in their order, and the next ones at once.
    pub(super) fn give_answers(&self) {
        let held = self.held.lock().unwrap().take();
        held.into_iter().flatten().for_each(|give| give());
    }

    fn answer<T: Send + 'static>(&self, answer: T) -> Receiver<T> {
        let (send, receive) = channel();
        // The window may be gone by the time an answer that was held back is given.
        let give = move || drop(send.send(answer));
        match &mut *self.held.lock().unwrap() {
            Some(held) => held.push(Box::new(give)),
            None => give(),
        }
        receive
    }
}

impl RecoveryStore for Visit {
    fn list(&self) -> Receiver<Result<Vec<Kept>, String>> {
        self.lists.fetch_add(1, Ordering::SeqCst);
        let kept = self.storage.copies().iter().filter_map(|(id, copy)| copy.listed(id)).collect();
        self.answer(Ok(kept))
    }

    fn new_id(&self) -> String {
        format!("recovery-{}", self.storage.number())
    }

    fn prepare(&self) {
        self.is_prepared.store(true, Ordering::SeqCst);
    }

    fn write(&self, id: &str, info: &str, bytes: Vec<u8>) -> Receiver<Result<(), StoreRefusal>> {
        self.clock.advance(*self.cost.lock().unwrap());
        self.answer(self.storage.write(id, info, bytes, self.number))
    }

    fn read(&self, id: &str) -> Receiver<Result<Vec<u8>, String>> {
        let read = match self.storage.copies().get_mut(id) {
            None => Err("The copy no longer exists.".to_owned()),
            Some(copy) if copy.holder.is_some() => Err("The copy is open in another page.".to_owned()),
            Some(copy) => {
                copy.holder = Some(self.number);
                Ok(copy.bytes.clone())
            }
        };
        self.answer(read)
    }

    fn release(&self, id: &str) {
        if let Some(copy) = self.storage.copies().get_mut(id).filter(|copy| copy.holder == Some(self.number)) {
            copy.holder = None;
        }
    }

    fn discard(&self, id: &str) -> Receiver<Result<(), String>> {
        let mut copies = self.storage.copies();
        let elsewhere = copies.get(id).is_some_and(|copy| copy.holder.is_some_and(|holder| holder != self.number));
        let gone = if elsewhere {
            Err("The copy is open in another page.".to_owned())
        } else {
            copies.remove(id);
            Ok(())
        };
        self.answer(gone)
    }

    fn retire(&self, id: &str) {
        if let Some(copy) = self.storage.copies().get_mut(id) {
            copy.retired = true;
        }
    }

    fn leaving(&self) -> bool {
        self.leaving.load(Ordering::SeqCst)
    }

    fn closing(&self) -> bool {
        self.closing.load(Ordering::SeqCst)
    }
}

impl Drop for Visit {
    fn drop(&mut self) {
        let mut copies = self.storage.copies();
        copies.retain(|_, copy| !copy.retired);
        copies.values_mut().filter(|copy| copy.holder == Some(self.number)).for_each(|copy| copy.holder = None);
    }
}
