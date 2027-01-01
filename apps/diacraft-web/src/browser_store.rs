//! The browser version's place for large data: the browser's own database, as a few named stores of records.
//!
//! [`PageDatabase`] is what a caller sees: every call returns at once and the answer comes on a channel, as in the window's file host. [`MemoryDatabase`] is one over a map, which the
//! tests use, and `browser_store/web.rs` (`wasm32` only) is the browser's. The database is opened at the first call and not at the start of the page, and only a change makes one that is
//! not there, so a visit that stores nothing leaves none behind. A later version adds a row to [`STORES`] and raises [`VERSION`]: an upgrade makes the stores that are missing and never empties or removes one.
//! The page asks for no lasting storage (`navigator.storage.persist`): the browser may clear what is kept.

#[cfg(target_arch = "wasm32")]
pub mod web;

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};

use diacraft_ui_egui::StoreRefusal;

/// The name of the database.
pub const DATABASE: &str = "diacraft";

/// The version of the database, which an upgrade goes to.
pub const VERSION: u32 = 1;

/// The stores of the database, each with the version that brought it.
pub const STORES: &[(&str, u32)] = &[("recovery", 1), ("recovery_info", 1)];

/// The most records one listing gives.
pub const MOST_LISTED: usize = 1_000;

/// The most characters of the browser's words, and of the words about a record, that a refusal keeps.
pub const MOST_WORDS: usize = 300;

/// Why a record that lacks a field, or holds another thing in one, is not read.
pub(crate) const OTHER_FORM: &str = "has another form than the one asked for";

/// A [`PageDatabase`] in memory, for tests: it keeps the same promises as the browser's, and has a room in bytes for the keys, the names of the fields and what they hold.
#[derive(Debug)]
pub struct MemoryDatabase {
    stores: Mutex<Stores>,
    room: usize,
}

/// The database of the page, or a stand-in: named stores of records by key. Every call returns at once, and the answer comes on the channel.
pub trait PageDatabase: Send + Sync {
    /// A change will come: the database is opened, and made where it is not there, so that the change has it at once. A page that is being left has no time to open one.
    fn prepare(&self) {}

    /// Takes all `steps` in one transaction: all of them are there, or none.
    fn change(&self, steps: Vec<Step>) -> Receiver<Result<(), StoreRefusal>>;

    /// The record at `key` of `store` with the fields of `form`, `None` when nothing is there. A record of another form is [`StoreRefusal::Failed`].
    fn read(&self, store: &'static str, key: &str, form: Form) -> Receiver<Result<Option<Record>, StoreRefusal>>;

    /// The records of `store` by key, in the order of the keys and at most `most` of them, which is at most [`MOST_LISTED`]. A record of another form is left out. Neither this nor
    /// [`PageDatabase::read`] makes a database that is not there: it has no records.
    fn list(&self, store: &'static str, most: usize, form: Form) -> Receiver<Result<Vec<(String, Record)>, StoreRefusal>>;
}

/// What a field of a record holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Text.
    Text,
    /// Bytes, which the database keeps as they are and not as text.
    Bytes,
    /// A number.
    Number,
}

/// One field of a record.
#[derive(Debug, Clone, PartialEq)]
pub enum Field {
    /// Text.
    Text(String),
    /// Bytes: a `Uint8Array` in the browser, and no text.
    Bytes(Vec<u8>),
    /// A number.
    Number(f64),
}

/// One step of a change.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Puts `record` at `key` of `store`, over whatever is there.
    Put {
        /// The store.
        store: &'static str,
        /// The key.
        key: String,
        /// What is kept there.
        record: Record,
    },
    /// Removes what is at `key` of `store`. Nothing there is no error.
    Delete {
        /// The store.
        store: &'static str,
        /// The key.
        key: String,
    },
}

/// A record: an object with these fields.
pub type Record = Vec<(&'static str, Field)>;

/// The fields a caller asks a record to have, each by name with what it holds. Other fields of the record are left out of the answer.
pub type Form = &'static [(&'static str, Kind)];

/// The records of each store of a [`MemoryDatabase`], by key.
type Stores = BTreeMap<&'static str, BTreeMap<String, Record>>;

impl MemoryDatabase {
    /// An empty database, with the stores of [`STORES`], that holds at most `room` bytes.
    pub fn with_room(room: usize) -> MemoryDatabase {
        MemoryDatabase { stores: Mutex::new(STORES.iter().map(|&(name, _)| (name, BTreeMap::new())).collect()), room }
    }

    fn held(&self) -> MutexGuard<'_, Stores> {
        // A caller that panicked while it held the lock left the stores whole: they are replaced in one move.
        self.stores.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn apply(&self, steps: Vec<Step>) -> Result<(), StoreRefusal> {
        let mut stores = self.held();
        // The steps are taken on a copy, which replaces the stores only when every step is taken and the room holds them.
        let mut next = stores.clone();
        for step in steps {
            match step {
                Step::Put { store, key, record } => {
                    records_of_mut(&mut next, store)?.insert(key, record);
                }
                Step::Delete { store, key } => {
                    records_of_mut(&mut next, store)?.remove(&key);
                }
            }
        }
        if bytes_held(&next) > self.room {
            return Err(StoreRefusal::Full);
        }
        *stores = next;
        Ok(())
    }
}

impl PageDatabase for MemoryDatabase {
    fn change(&self, steps: Vec<Step>) -> Receiver<Result<(), StoreRefusal>> {
        answered(self.apply(steps))
    }

    fn read(&self, store: &'static str, key: &str, form: Form) -> Receiver<Result<Option<Record>, StoreRefusal>> {
        let stores = self.held();
        answered(records_of(&stores, store).and_then(|records| match records.get(key) {
            None => Ok(None),
            Some(record) => shaped(record, form).map(Some).ok_or_else(|| unreadable(store, key, OTHER_FORM)),
        }))
    }

    fn list(&self, store: &'static str, most: usize, form: Form) -> Receiver<Result<Vec<(String, Record)>, StoreRefusal>> {
        let stores = self.held();
        answered(records_of(&stores, store).map(|records| {
            let mut keys: Vec<&String> = records.keys().collect();
            // The browser orders text keys by their UTF-16 units, which is not the order of their UTF-8 bytes above U+FFFF.
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            let first = keys.into_iter().take(most.min(MOST_LISTED));
            first.filter_map(|key| Some((key.clone(), shaped(records.get(key)?, form)?))).collect()
        }))
    }
}

/// The stores of `table` that an upgrade makes: those that are not there, in the order of the table. An upgrade empties and removes none.
pub fn missing_stores<'a>(table: &[(&'a str, u32)], there: impl Fn(&str) -> bool) -> Vec<&'a str> {
    table.iter().map(|&(name, _)| name).filter(|name| !there(name)).collect()
}

/// What the browser's error `name`, with its `message`, means: a full disk or quota, or else a failure in the browser's words.
pub fn judge(name: &str, message: &str) -> StoreRefusal {
    if name == "QuotaExceededError" {
        return StoreRefusal::Full;
    }
    let words = if message.is_empty() { name } else { message };
    StoreRefusal::Failed(words.chars().take(MOST_WORDS).collect())
}

/// What an error of the opening of the database means: as [`judge`] says, and the errors of a browser that keeps this page from its databases are [`StoreRefusal::Forbidden`].
pub fn judge_opening(name: &str, message: &str) -> StoreRefusal {
    if matches!(name, "SecurityError" | "InvalidStateError" | "UnknownError") {
        return StoreRefusal::Forbidden;
    }
    judge(name, message)
}

/// The refusal for a record that is not read, and `why`.
pub(crate) fn unreadable(store: &str, key: &str, why: &str) -> StoreRefusal {
    StoreRefusal::Failed(format!("the record \"{key}\" of {store} {why}").chars().take(MOST_WORDS).collect())
}

/// A channel that holds its answer already.
fn answered<T>(answer: T) -> Receiver<T> {
    let (sender, receiver) = channel();
    // The receiver is in hand, so the send cannot fail.
    let _ = sender.send(answer);
    receiver
}

/// The refusal for a store the database does not have.
fn no_such_store(store: &str) -> StoreRefusal {
    StoreRefusal::Failed(format!("there is no store {store}"))
}

fn records_of<'a>(stores: &'a Stores, store: &str) -> Result<&'a BTreeMap<String, Record>, StoreRefusal> {
    stores.get(store).ok_or_else(|| no_such_store(store))
}

fn records_of_mut<'a>(stores: &'a mut Stores, store: &str) -> Result<&'a mut BTreeMap<String, Record>, StoreRefusal> {
    stores.get_mut(store).ok_or_else(|| no_such_store(store))
}

/// The bytes that `stores` take: the keys, the names of the fields and what they hold.
fn bytes_held(stores: &Stores) -> usize {
    let records = stores.values().flatten();
    records.fold(0, |total, (key, record)| {
        record
            .iter()
            .fold(total.saturating_add(key.len()), |total, (name, field)| total.saturating_add(name.len()).saturating_add(field_bytes(field)))
    })
}

fn field_bytes(field: &Field) -> usize {
    match field {
        Field::Text(text) => text.len(),
        Field::Bytes(bytes) => bytes.len(),
        Field::Number(number) => size_of_val(number),
    }
}

/// The fields of `record` that `form` asks for, in its order; `None` when one is missing or holds another thing. A name that is there twice holds what was put last, as an object does.
fn shaped(record: &Record, form: Form) -> Option<Record> {
    form.iter()
        .map(|&(name, kind)| {
            let (_, field) = record.iter().rev().find(|(held, _)| *held == name)?;
            let fits = matches!((field, kind), (Field::Text(_), Kind::Text) | (Field::Bytes(_), Kind::Bytes) | (Field::Number(_), Kind::Number));
            fits.then(|| (name, field.clone()))
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-web/src/browser_store/tests.rs"]
mod tests;
