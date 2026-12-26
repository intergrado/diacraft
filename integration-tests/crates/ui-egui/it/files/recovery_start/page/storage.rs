//! The storage of a browser as the tests stand in for it: it stays when a page ends, and the next visit finds the copies in it.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use diacraft_ui_egui::StoreRefusal;

use super::stored::Stored;

/// The storage of a browser, which outlives its visits.
#[derive(Default)]
pub(super) struct Storage {
    copies: Mutex<BTreeMap<String, Stored>>,
    /// The numbers given to copies and to visits.
    numbers: AtomicU32,
    writes: AtomicUsize,
    /// The most copies there is room for, none for as many as come.
    room: Mutex<Option<usize>>,
    /// What every write is refused with.
    refusal: Mutex<Option<StoreRefusal>>,
}

impl Storage {
    pub(super) fn new() -> Arc<Storage> {
        Arc::default()
    }

    pub(super) fn number(&self) -> u32 {
        self.numbers.fetch_add(1, Ordering::SeqCst)
    }

    pub(super) fn copies(&self) -> MutexGuard<'_, BTreeMap<String, Stored>> {
        self.copies.lock().unwrap()
    }

    /// Puts a copy there that a page which has ended left.
    pub(super) fn put(&self, id: &str, info: Option<String>, bytes: Vec<u8>) {
        self.copies().insert(id.to_owned(), Stored { info, bytes, holder: None, retired: false });
    }

    /// How many copies there are, held or not.
    pub(super) fn len(&self) -> usize {
        self.copies().len()
    }

    pub(super) fn has(&self, id: &str) -> bool {
        self.copies().contains_key(id)
    }

    /// How many writes were asked for, whatever became of them.
    pub(super) fn writes(&self) -> usize {
        self.writes.load(Ordering::SeqCst)
    }

    pub(super) fn set_room(&self, copies: usize) {
        *self.room.lock().unwrap() = Some(copies);
    }

    pub(super) fn refuse_writes(&self, refusal: Option<StoreRefusal>) {
        *self.refusal.lock().unwrap() = refusal;
    }

    /// Puts the copy `id` of the visit `holder` in the place of the one of that id.
    pub(super) fn write(&self, id: &str, info: &str, bytes: Vec<u8>, holder: u32) -> Result<(), StoreRefusal> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        if let Some(refusal) = self.refusal.lock().unwrap().clone() {
            return Err(refusal);
        }
        let mut copies = self.copies();
        let others = copies.keys().filter(|other| *other != id).count();
        if self.room.lock().unwrap().is_some_and(|room| others >= room) {
            return Err(StoreRefusal::Full);
        }
        copies.insert(id.to_owned(), Stored { info: Some(info.to_owned()), bytes, holder: Some(holder), retired: false });
        Ok(())
    }
}
