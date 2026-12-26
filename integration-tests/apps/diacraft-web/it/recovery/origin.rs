//! What a browser keeps for the address of the page: its database, its `localStorage`, its locks and its clock, which every tab of the page shares.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use diacraft_browser::browser_store::{Field, Form, Kind, MOST_LISTED, MemoryDatabase, PageDatabase, Step};
use diacraft_browser::recovery_store::{GONE_KEY, Gone};

use crate::prefs::Map;

/// The time on the browser's clock when a test begins.
pub(super) const START: f64 = 1_790_000_000_000.0;

const DETAILS: Form = &[("info", Kind::Text), ("length", Kind::Number), ("written", Kind::Number)];
const DRAWING: Form = &[("info", Kind::Text), ("bytes", Kind::Bytes)];

/// What a browser keeps for the address of the page.
pub(super) struct Origin {
    pub(super) database: MemoryDatabase,
    pub(super) local: Map,
    /// The tab that holds each lock.
    pub(super) locks: Mutex<BTreeMap<String, u32>>,
    pub(super) has_locks: bool,
    /// The database was made: the browser has something of the page's.
    pub(super) is_made: AtomicBool,
    /// The browser keeps the page from its database.
    pub(super) is_forbidden: AtomicBool,
    now: Mutex<f64>,
    number: AtomicU32,
}

impl Origin {
    /// A browser with locks and room for everything.
    pub(super) fn new() -> Arc<Origin> {
        Origin::with(true, usize::MAX)
    }

    pub(super) fn with(has_locks: bool, room: usize) -> Arc<Origin> {
        Arc::new(Origin {
            database: MemoryDatabase::with_room(room),
            local: Map::default(),
            locks: Mutex::default(),
            has_locks,
            is_made: AtomicBool::new(false),
            is_forbidden: AtomicBool::new(false),
            now: Mutex::new(START),
            number: AtomicU32::new(0),
        })
    }

    pub(super) fn now(&self) -> f64 {
        *self.now.lock().unwrap()
    }

    /// Sets the clock `ms` milliseconds on, or back.
    pub(super) fn pass(&self, ms: f64) {
        *self.now.lock().unwrap() += ms;
    }

    /// A number that was not given before.
    pub(super) fn number(&self) -> u32 {
        self.number.fetch_add(1, Ordering::SeqCst)
    }

    /// Whether nothing at all is kept for the page.
    pub(super) fn is_empty(&self) -> bool {
        !self.is_made.load(Ordering::SeqCst) && self.local.names().is_empty()
    }

    fn change(&self, steps: Vec<Step>) {
        self.is_made.store(true, Ordering::SeqCst);
        self.database.change(steps).try_recv().unwrap().unwrap();
    }

    /// Puts a copy in the database as an earlier visit left it. Its details say `length` bytes, whatever it has.
    pub(super) fn put(&self, id: &str, info: &str, bytes: &[u8], length: f64, written: f64) {
        let drawing = vec![("info", Field::Text(info.to_owned())), ("bytes", Field::Bytes(bytes.to_vec()))];
        let details = vec![("info", Field::Text(info.to_owned())), ("length", Field::Number(length)), ("written", Field::Number(written))];
        self.change(vec![
            Step::Put { store: "recovery", key: id.to_owned(), record: drawing },
            Step::Put { store: "recovery_info", key: id.to_owned(), record: details },
        ]);
    }

    /// The keys of the copies, which are the same in both stores.
    pub(super) fn keys(&self) -> Vec<String> {
        let keys = |store: &'static str, form: Form| -> Vec<String> {
            let listed = self.database.list(store, MOST_LISTED, form).try_recv().unwrap().unwrap();
            listed.into_iter().map(|(key, _)| key).collect()
        };
        let (drawings, details) = (keys("recovery", DRAWING), keys("recovery_info", DETAILS));
        assert_eq!(drawings, details, "a copy is in both stores or in none");
        details
    }

    /// The text beside the copy `id`, its length and its time, and its drawing.
    pub(super) fn copy(&self, id: &str) -> (String, f64, f64, Vec<u8>) {
        let read = |store: &'static str, form: Form| self.database.read(store, id, form).try_recv().unwrap().unwrap().expect("the copy is there");
        let (details, drawing) = (read("recovery_info", DETAILS), read("recovery", DRAWING));
        let [(_, Field::Text(info)), (_, Field::Number(length)), (_, Field::Number(written))] = <[_; 3]>::try_from(details).unwrap() else {
            panic!("another form")
        };
        let [(_, Field::Text(beside)), (_, Field::Bytes(bytes))] = <[_; 2]>::try_from(drawing).unwrap() else { panic!("another form") };
        assert_eq!(beside, info, "both records of a copy say the same");
        (info, length, written, bytes)
    }

    /// The ids that are noted as not to be offered again.
    pub(super) fn gone(&self) -> Vec<String> {
        let ids = Gone::new(Arc::new(self.local.clone())).ids();
        assert_eq!(ids.is_empty(), self.local.value(GONE_KEY).is_none(), "the key is there while there are some");
        ids
    }
}
