//! The ids of the copies that are not to be offered again, in the page's `localStorage`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use super::{GONE_KEY, Gone, MOST_GONE, Storage};

/// A storage over a map, which can be one that may not be used.
#[derive(Default)]
struct Map {
    keys: Mutex<BTreeMap<String, String>>,
    is_forbidden: bool,
}

impl Map {
    fn text(&self) -> Option<String> {
        self.keys.lock().unwrap().get(GONE_KEY).cloned()
    }

    fn allowed(&self) -> Result<(), String> {
        if self.is_forbidden { Err("not here".to_owned()) } else { Ok(()) }
    }
}

impl Storage for Map {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        self.allowed()?;
        Ok(self.keys.lock().unwrap().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.allowed()?;
        self.keys.lock().unwrap().insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), String> {
        self.allowed()?;
        self.keys.lock().unwrap().remove(key);
        Ok(())
    }

    fn keys(&self) -> Result<Vec<String>, String> {
        Ok(self.keys.lock().unwrap().keys().cloned().collect())
    }
}

fn id(number: usize) -> String {
    format!("recovery-1-{number}")
}

#[test]
fn an_id_is_there_at_once_and_the_key_goes_with_the_last() {
    let map = Arc::new(Map::default());
    let gone = Gone::new(map.clone());
    assert_eq!((gone.ids(), map.text()), (Vec::new(), None));
    gone.add(&id(1));
    gone.add(&id(2));
    gone.add(&id(1));
    assert_eq!(map.text().as_deref(), Some("recovery-1-1 recovery-1-2"));
    gone.forget(&[id(1), id(9)]);
    assert_eq!(gone.ids(), [id(2)]);
    gone.forget(&[id(2)]);
    assert_eq!(map.text(), None);
    gone.forget(&[id(2)]);
    assert_eq!(map.text(), None);
}

/// The sixty-fifth has the oldest go.
#[test]
fn sixty_four_are_kept() {
    let map = Arc::new(Map::default());
    let gone = Gone::new(map);
    (0..=MOST_GONE).for_each(|number| gone.add(&id(number)));
    let ids = gone.ids();
    assert_eq!((ids.len(), MOST_GONE), (64, 64));
    assert_eq!((ids.first(), ids.last()), (Some(&id(1)), Some(&id(64))));
}

/// The text may be anything: a person can write there.
#[test]
fn what_is_no_id_is_left_out() {
    let map = Arc::new(Map::default());
    let many = vec!["recovery-5-5"; 1_000].join(" ");
    for (text, ids) in [("", 0), ("  ", 0), ("x recovery-1-1  recovery-1-2 {}", 2), (many.as_str(), 64)] {
        map.set(GONE_KEY, text).unwrap();
        assert_eq!(Gone::new(map.clone()).ids().len(), ids, "{text:.40}");
    }
}

#[test]
fn a_storage_that_may_not_be_used_has_none() {
    let map = Arc::new(Map { is_forbidden: true, ..Map::default() });
    let gone = Gone::new(map.clone());
    gone.add(&id(1));
    gone.forget(&[id(1)]);
    assert!(gone.ids().is_empty() && map.text().is_none());
}
