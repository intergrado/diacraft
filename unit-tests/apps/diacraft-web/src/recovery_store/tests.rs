//! The recovery store's answer about whether the page is inside its `beforeunload` step, apart from a page that is only hidden.

use std::collections::BTreeMap;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::RecoveryStore;

use super::{PageRecovery, PageSide};
use crate::browser_store::MemoryDatabase;
use crate::prefs::Storage;

/// A page side and storage for a store that is only asked whether it is closing: the clock stands still, every lock is free and storage is a map.
#[derive(Default)]
struct Page {
    keys: Mutex<BTreeMap<String, String>>,
}

impl PageSide for Page {
    fn now(&self) -> f64 {
        0.0
    }

    fn random(&self) -> u64 {
        0
    }

    fn has_locks(&self) -> bool {
        false
    }

    fn held(&self) -> Receiver<Result<Vec<String>, String>> {
        answered(Ok(Vec::new()))
    }

    fn claim(&self, _id: &str) -> Receiver<bool> {
        answered(true)
    }

    fn release(&self, _id: &str) {}

    fn claim_again(&self, _ids: Vec<String>) -> Receiver<Vec<String>> {
        answered(Vec::new())
    }

    fn show_copy(&self, _written: Option<f64>) {}
}

impl Storage for Page {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.keys.lock().unwrap().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.keys.lock().unwrap().insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), String> {
        self.keys.lock().unwrap().remove(key);
        Ok(())
    }

    fn keys(&self) -> Result<Vec<String>, String> {
        Ok(self.keys.lock().unwrap().keys().cloned().collect())
    }
}

fn answered<T>(answer: T) -> Receiver<T> {
    let (sender, receiver) = std::sync::mpsc::channel();
    drop(sender.send(answer));
    receiver
}

#[test]
fn the_store_is_closing_only_during_the_beforeunload_step() {
    let store = PageRecovery::new(Arc::new(MemoryDatabase::with_room(1024)), Arc::new(Page::default()), Arc::new(Page::default()));
    assert!(!store.closing(), "a page that has just opened is not closing");
    store.set_closing(true);
    assert!(store.closing(), "inside the beforeunload step");
    store.set_closing(false);
    assert!(!store.closing(), "after the step");
    store.leave(true);
    assert!(!store.closing(), "a hidden page is leaving, not closing");
    store.leave(false);
    assert!(!store.closing());
}
