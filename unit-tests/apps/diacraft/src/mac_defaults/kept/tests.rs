use std::cell::RefCell;
use std::rc::Rc;

use super::{Kept, Store, Values};

/// A store in memory that the test and the guard share: the test is the run that changes it.
#[derive(Clone, Default)]
struct Fake {
    values: Rc<RefCell<Values>>,
    /// The keys the guard wrote or removed, in order.
    written: Rc<RefCell<Vec<String>>>,
    refuses_read: bool,
    refuses_key: Option<&'static str>,
}

impl Fake {
    fn with(pairs: &[(&str, &str)]) -> Self {
        let fake = Self::default();
        for (key, value) in pairs {
            fake.set(key, value);
        }
        fake
    }

    fn set(&self, key: &str, value: &str) {
        self.values.borrow_mut().insert(key.to_owned(), value.to_owned());
    }

    fn unset(&self, key: &str) {
        self.values.borrow_mut().remove(key);
    }

    fn pairs(&self) -> Vec<(String, String)> {
        self.values.borrow().clone().into_iter().collect()
    }
}

impl Store for Fake {
    fn values(&self) -> Result<Values, String> {
        if self.refuses_read {
            return Err("the store cannot be read".to_owned());
        }
        Ok(self.values.borrow().clone())
    }

    fn write(&self, key: &str, value: &str) -> Result<(), String> {
        if self.refuses_key == Some(key) {
            return Err(format!("{key} cannot be written"));
        }
        self.written.borrow_mut().push(key.to_owned());
        self.set(key, value);
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), String> {
        self.written.borrow_mut().push(key.to_owned());
        self.unset(key);
        Ok(())
    }
}

fn pair(key: &str, value: &str) -> (String, String) {
    (key.to_owned(), value.to_owned())
}

/// A panel's last folder is changed, a key is removed and one is added while the run is on: at its end the store holds what it held, and a key the run left alone
/// is not written.
#[test]
fn what_a_run_changes_is_put_back_key_by_key_when_it_ends() {
    let store = Fake::with(&[("last folder", "/home/person"), ("panel size", "800 600"), ("untouched", "yes")]);
    let before = store.pairs();
    let kept = Kept::of(store.clone()).unwrap();
    store.set("last folder", "/tmp/test-run");
    store.unset("panel size");
    store.set("panel expanded", "yes");
    drop(kept);
    assert_eq!(store.pairs(), before);
    assert_eq!(*store.written.borrow(), ["panel expanded", "last folder", "panel size"]);
}

#[test]
fn a_run_that_changes_nothing_writes_nothing_to_the_store() {
    let store = Fake::with(&[("last folder", "/home/person")]);
    drop(Kept::of(store.clone()).unwrap());
    assert!(store.written.borrow().is_empty());
}

#[test]
fn a_store_that_was_empty_is_left_empty() {
    let store = Fake::default();
    let kept = Kept::of(store.clone()).unwrap();
    store.set("panel size", "800 600");
    drop(kept);
    assert_eq!(store.pairs(), []);
}

#[test]
fn a_panic_of_the_run_puts_the_store_back_too() {
    let store = Fake::with(&[("last folder", "/home/person")]);
    let changed = store.clone();
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _kept = Kept::of(changed.clone()).unwrap();
        changed.set("last folder", "/tmp/test-run");
        panic!("the window's graphics failed");
    }));
    assert!(unwound.is_err());
    assert_eq!(store.pairs(), [pair("last folder", "/home/person")]);
}

/// A store that cannot be read at the start is not touched at the end: nothing is known to put back.
#[test]
fn a_store_that_cannot_be_read_is_left_alone() {
    let store = Fake { refuses_read: true, ..Fake::with(&[("last folder", "/home/person")]) };
    assert_eq!(Kept::of(store.clone()).err(), Some("the store cannot be read".to_owned()));
    assert!(store.written.borrow().is_empty());
}

#[test]
fn a_key_that_cannot_be_written_does_not_stop_the_others() {
    let store = Fake { refuses_key: Some("a"), ..Fake::with(&[("a", "1"), ("b", "2")]) };
    let kept = Kept::of(store.clone()).unwrap();
    store.set("a", "changed");
    store.set("b", "changed");
    drop(kept);
    assert_eq!(store.pairs(), [pair("a", "changed"), pair("b", "2")]);
}
