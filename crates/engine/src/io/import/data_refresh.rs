//! A refresh of linked data (part E): what the rows a file holds are to the rows a data set holds,
//! and what a session remembers of the files it may read. The commands are `cmd/data/data_refresh.rs`, the writes to the drawing [`crate::draw::data_refresh`], and the file
//! is read by [`crate::data_import::reread`].

mod rounded_keys;
mod rows_by_key;
mod yes;

pub(crate) use rows_by_key::RowsByKey;
pub(crate) use yes::Yes;

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use diacraft_doc::data_sets::{Cell, ColumnType, DataSet, DataSetError, Key, KeyValue, MAX_DATA_COLUMNS, Row};
use serde_json::Value;

use crate::cmd::{FilesRead, ReadHalf};
use rounded_keys::as_the_file_has_them;

/// Most files a session remembers as ones it may read. Past it a file is asked for again, which is safe.
const MAX_TRUSTED_FILES: usize = 4_096;

/// Most data sets whose last try a session remembers, over all the drawings it has had.
const MAX_TRIES: usize = 4_096;

/// What a session remembers about the files of data sets, and what was read of them beside it for its next command. It is no part of a drawing: nothing of it is saved, and Undo changes none of it.
#[derive(Debug, Default)]
pub(crate) struct FileMemory {
    /// The paths picked in this session (an import, Change Data Source) or said to be read, each with whose yes it is. Shared with the command that is running, so that one
    /// that fails can take back what it added.
    trusted: Arc<HashMap<Box<str>, Yes>>,
    /// When a data set was last read or failed to be read, in seconds since 1970, by the drawing and the data set: one that failed is not due again at once.
    tries: HashMap<(u64, u32), i64>,
    /// Each yes given since this memory was made for a reading beside the session ([`FileMemory::beside`]); `None` for the session's own.
    given: Option<Vec<(Box<str>, Yes)>>,
    /// What was read beside the session for the command that runs next.
    held: Option<FilesRead>,
}

/// The rows a refresh gives a data set.
#[derive(Debug)]
pub(crate) struct Matched {
    /// The new rows, in the order of the file, each with its id.
    pub rows: Vec<Row>,
    /// The ids of the rows that match none the set had.
    pub added: Vec<u32>,
    /// How many rows of the set matched none of the file's.
    pub removed: usize,
    /// The rows whose key another row has too, which a shape linked to one cannot tell from the other.
    pub repeated: HashSet<u32>,
}

/// What the entries of one key say of the rows of that key that the import left out.
#[derive(Debug, Default)]
struct Gone {
    /// How many rows.
    rows: usize,
    /// Each row's number among the rows of the key, counted from 1, for the entries that hold one.
    numbers: HashSet<usize>,
}

impl FileMemory {
    /// Notes the yes of whoever this thread works for to this file, for the rest of the session. The person's takes the place of a program's, and no program changes the person's.
    ///
    /// For a program this is called only once its roots let the file be read and it was read ([`FileMemory::read`]).
    pub(crate) fn trust(&mut self, path: &str) {
        self.adopt(path, Yes::of_the_caller());
    }

    /// As [`FileMemory::trust`], for a yes that was given where the file was read, which may be beside the session.
    pub(crate) fn adopt(&mut self, path: &str, yes: Yes) {
        let is_the_persons = self.trusted.get(path).map(|known| matches!(known, Yes::Person));
        if !takes(is_the_persons, self.trusted.len()) {
            return;
        }
        if let Some(given) = &mut self.given {
            given.push((Box::from(path), yes.clone()));
        }
        Arc::make_mut(&mut self.trusted).insert(Box::from(path), yes);
    }

    /// The files said to be read as they are now, for a reading beside the session: what it is given a yes for is told by [`FileMemory::into_given`], and the session adopts it.
    pub(crate) fn beside(&self) -> FileMemory {
        FileMemory { trusted: Arc::clone(&self.trusted), given: Some(Vec::new()), ..FileMemory::default() }
    }

    /// Each yes given to a reading beside the session, with whose it is.
    pub(crate) fn into_given(self) -> Vec<(Box<str>, Yes)> {
        self.given.unwrap_or_default()
    }

    /// Keeps what was read beside the session for the command that runs next, or lets go of it.
    pub(crate) fn hold(&mut self, read: Option<FilesRead>) {
        self.held = read;
    }

    /// What was read beside the session for this call of the command `cmd`. It is given once, and a call it was not read for gets nothing: the command then reads its file itself.
    pub(crate) fn take_held(&mut self, cmd: &str, params: &Value) -> Option<ReadHalf> {
        self.held.take().and_then(|held| held.for_call(cmd, params))
    }

    /// Whether the file at `path` may be read without asking.
    pub(crate) fn trusts(&self, path: &str) -> bool {
        self.trusted.get(path).is_some_and(|yes| yes.holds(path))
    }

    /// Runs `read`, which reads the file at `path`, when it may be read without asking, and by the yes that says so; `None` when none does.
    pub(crate) fn read_trusted<T>(&self, path: &str, read: impl FnOnce() -> T) -> Option<T> {
        self.trusted.get(path).filter(|yes| yes.holds(path)).map(|yes| yes.read(read))
    }

    /// [`FileMemory::read_trusted`], or with `yes_now`, the yes the caller gives with the call, by that one. The person's yes is kept as it was given, whether or not the file can be read
    /// now. **A program's is kept only when the file was read**: a file its roots refuse it is not one the session may read.
    pub(crate) fn read<T>(&mut self, path: &str, yes_now: bool, read: impl FnOnce() -> Result<T, String>) -> Option<Result<T, String>> {
        if !yes_now {
            return self.read_trusted(path, read);
        }
        let done = read();
        if done.is_ok() || matches!(Yes::of_the_caller(), Yes::Person) {
            self.trust(path);
        }
        Some(done)
    }

    /// The files said to be read, as they are.
    pub(crate) fn trusted_files(&self) -> Arc<HashMap<Box<str>, Yes>> {
        Arc::clone(&self.trusted)
    }

    /// Puts back the files taken by [`FileMemory::trusted_files`].
    pub(crate) fn put_back_trusted(&mut self, trusted: Arc<HashMap<Box<str>, Yes>>) {
        self.trusted = trusted;
    }

    pub(crate) fn note_try(&mut self, drawing: u64, set: u32, now: i64) {
        if self.tries.len() >= MAX_TRIES && !self.tries.contains_key(&(drawing, set)) {
            self.tries.clear();
        }
        self.tries.insert((drawing, set), now);
    }

    pub(crate) fn last_try(&self, drawing: u64, set: u32) -> Option<i64> {
        self.tries.get(&(drawing, set)).copied()
    }
}

/// Whether a yes to a file is noted, by whether the one that is noted for it is the person's (`None` when none is) and how many files have one: the person's is never changed, and past
/// [`MAX_TRUSTED_FILES`] no file gets its first.
fn takes(is_the_persons: Option<bool>, files: usize) -> bool {
    match is_the_persons {
        Some(persons) => !persons,
        None => files < MAX_TRUSTED_FILES,
    }
}

/// Seconds since 1970 of a time as a data set keeps it, `YYYY-MM-DDThh:mm:ss` in UTC; `None` for anything else.
pub(crate) fn seconds_of(time: &str) -> Option<i64> {
    let at: jiff::civil::DateTime = time.parse().ok()?;
    Some(at.duration_since(jiff::civil::DateTime::constant(1970, 1, 1, 0, 0, 0, 0)).as_secs())
}

/// Whether a data set that refreshes every `minutes` is due at `now`, when it was last read or tried at `last`. 0 minutes is never due, one never read is due at once.
pub(crate) fn is_due(minutes: u32, last: Option<i64>, now: i64) -> bool {
    if minutes == 0 {
        return false;
    }
    last.is_none_or(|last| now.saturating_sub(last) >= i64::from(minutes).saturating_mul(60))
}

/// A row's value in a key column from the text `rows_left_out` keeps: a blank cell is kept as the empty text.
fn left_out_value(set: &DataSet, identity: &str, text: &str) -> KeyValue {
    let cell: Cell = (!text.is_empty()).then(|| Box::from(text));
    set.column(identity).map_or(KeyValue::Blank, |column| KeyValue::of(column.kind, &cell))
}

/// Whether each of `rows`, the data rows of a file in the order of the set's columns, was left out at import: by its key values, or by
/// its place for a set keyed by row order. A row the file did not hold at the import is kept.
///
/// A row the set holds that has the key of a row left out is kept: it takes the row of the file that it matches, and the other rows of that key stay out ([`held_by_set`]).
pub(crate) fn left_out(set: &DataSet, entries: &[Vec<Arc<str>>], rows: &[Vec<Cell>]) -> Vec<bool> {
    if entries.is_empty() {
        return vec![false; rows.len()];
    }
    match set.key() {
        Key::RowOrder => {
            let places: HashSet<usize> = entries.iter().filter_map(|e| e.first()?.parse().ok()).collect();
            (1..=rows.len()).map(|place| places.contains(&place)).collect()
        }
        Key::Columns(named) => {
            let keys: Vec<Option<Vec<KeyValue>>> = rows.iter().map(|row| set.key_values(row)).collect();
            let gone = gone_keys(set, named, entries, &keys);
            let held = held_by_set(set, &gone, &keys, rows);
            keys.iter().zip(held).map(|(key, held)| !held && key.as_ref().is_some_and(|key| gone.contains_key(key))).collect()
        }
    }
}

/// What `entries`, the rows left out of a set keyed by the columns `named`, say of each of their keys. An entry holds the texts of the key columns and, when another row of the file had the key,
/// the row's number among the rows of that key; an entry of any other length says nothing. `keys` are the keys of the rows of the file.
fn gone_keys(set: &DataSet, named: &[Arc<str>], entries: &[Vec<Arc<str>>], keys: &[Option<Vec<KeyValue>>]) -> HashMap<Vec<KeyValue>, Gone> {
    let entries: Vec<&Vec<Arc<str>>> = entries.iter().filter(|e| e.len() == named.len() || e.len() == named.len().saturating_add(1)).collect();
    let texts = entries.iter().map(|entry| named.iter().zip(*entry).map(|(identity, text)| left_out_value(set, identity, text)).collect());
    let of_file: Vec<&[KeyValue]> = keys.iter().flatten().map(Vec::as_slice).collect();
    let of_entries = as_the_file_has_them(set, texts.collect(), &of_file);
    let mut gone: HashMap<Vec<KeyValue>, Gone> = HashMap::new();
    for (entry, key) in entries.into_iter().zip(of_entries) {
        let of_key = gone.entry(key).or_default();
        of_key.rows = of_key.rows.saturating_add(1);
        if let Some(number) = entry.get(named.len()).and_then(|text| text.parse().ok()).filter(|number| *number > 0) {
            of_key.numbers.insert(number);
        }
    }
    gone
}

/// The places in `keys` of the rows whose key is one of `gone`: those the import kept first, then those it left out, each in the order of the file. `held` counts the rows the set holds of
/// each key.
///
/// A row is told from the other rows of its key by its number among them, which the entry of a row left out holds. The numbers are read only while the file has as many rows of the key as it
/// had at the import (the rows the set holds and those left out); else the file's order is all there is to go by.
fn kept_first(gone: &HashMap<Vec<KeyValue>, Gone>, held: &HashMap<&[KeyValue], usize>, keys: &[Option<Vec<KeyValue>>]) -> Vec<usize> {
    let mut in_file: HashMap<&[KeyValue], usize> = HashMap::new();
    for key in keys.iter().flatten().filter(|key| gone.contains_key(*key)) {
        let count = in_file.entry(key).or_insert(0);
        *count = count.saturating_add(1);
    }
    let numbered = |key: &[KeyValue], of_key: &Gone| {
        of_key.numbers.len() == of_key.rows && in_file.get(key).copied() == held.get(key).map(|held| held.saturating_add(of_key.rows))
    };
    let mut number: HashMap<&[KeyValue], usize> = HashMap::new();
    let (mut kept, mut out) = (Vec::new(), Vec::new());
    for (at, key) in keys.iter().enumerate() {
        let Some((key, of_key)) = key.as_ref().and_then(|key| gone.get_key_value(key)) else { continue };
        let count = number.entry(key).or_insert(0);
        *count = count.saturating_add(1);
        if of_key.numbers.contains(count) && numbered(key, of_key) { out.push(at) } else { kept.push(at) }
    }
    kept.extend(out);
    kept
}

/// Whether each of `rows` is the row of the file that a row of `set` stands for, among the rows whose key is one of `gone`, the keys of the rows left out at import; `keys` are the keys
/// of `rows`.
///
/// A key can belong to a row that was kept and to one that was left out. A row of the set takes the first row of the file with its key and the very same values, then the first of its
/// key that is not taken yet, the rows the import kept before those it left out ([`kept_first`]), so that a row the person kept is not lost to the row they left out. The cost is the size
/// of the file: the rows are grouped by their key and values once, never compared in pairs.
fn held_by_set(set: &DataSet, gone: &HashMap<Vec<KeyValue>, Gone>, keys: &[Option<Vec<KeyValue>>], rows: &[Vec<Cell>]) -> Vec<bool> {
    let mut held = vec![false; rows.len()];
    // What the set holds of the keys that were left out too: the key and the values of each row.
    let mut wanted: Vec<(Vec<KeyValue>, &[Cell])> = Vec::new();
    for row in set.rows().iter() {
        if let Some(key) = set.key_values(&row.values).filter(|key| gone.contains_key(key)) {
            wanted.push((key, &*row.values));
        }
    }
    if wanted.is_empty() {
        return held;
    }
    let mut of_set: HashMap<&[KeyValue], usize> = HashMap::new();
    for (key, _) in &wanted {
        let count = of_set.entry(key).or_insert(0);
        *count = count.saturating_add(1);
    }
    let order = kept_first(gone, &of_set, keys);
    let mut same: HashMap<(&[KeyValue], &[Cell]), VecDeque<usize>> = HashMap::new();
    for &at in &order {
        if let (Some(Some(key)), Some(row)) = (keys.get(at), rows.get(at)) {
            same.entry((key.as_slice(), row.as_slice())).or_default().push_back(at);
        }
    }
    // The rows of the set with no row of the file that equals them, for each key.
    let mut owed: HashMap<&[KeyValue], usize> = HashMap::new();
    for (key, values) in &wanted {
        match same.get_mut(&(key.as_slice(), *values)).and_then(VecDeque::pop_front) {
            Some(at) => {
                if let Some(held) = held.get_mut(at) {
                    *held = true;
                }
            }
            None => {
                let count = owed.entry(key.as_slice()).or_insert(0);
                *count = count.saturating_add(1);
            }
        }
    }
    if !owed.is_empty() {
        take_owed(&mut held, &order, keys, owed);
    }
    held
}

/// Gives each row of the set that no row of the file equals (`owed`, counted by key) the first row of its key in `order` that none has taken yet, and marks it in `held`.
fn take_owed(held: &mut [bool], order: &[usize], keys: &[Option<Vec<KeyValue>>], mut owed: HashMap<&[KeyValue], usize>) {
    for &at in order {
        let Some(count) = keys.get(at).and_then(Option::as_deref).and_then(|key| owed.get_mut(key)) else { continue };
        let Some(taken) = held.get_mut(at) else { continue };
        if !*taken && *count > 0 {
            *taken = true;
            *count = count.saturating_sub(1);
        }
    }
}

/// What [`diacraft_doc::data_sets::Source::rows_left_out`] keeps of the rows of a file that `is_out` says were left out of a data set keyed by the columns `key`, each given as its place in a
/// row and its type: each such row's texts in those columns (a blank cell is the empty text), and its number among the rows of its key, counted from 1, when another row of the file has that key
/// too; or, for no key column, its place in the file. `rows` are all the rows of the file.
pub(crate) fn left_out_entries(key: &[(usize, ColumnType)], rows: &[Vec<Cell>], is_out: impl Fn(usize) -> bool) -> Vec<Vec<Arc<str>>> {
    if key.is_empty() {
        return (0..rows.len()).filter(|&at| is_out(at)).map(|at| vec![Arc::from(at.saturating_add(1).to_string())]).collect();
    }
    let keys: Vec<Vec<KeyValue>> = rows
        .iter()
        .map(|row| key.iter().map(|&(place, kind)| row.get(place).map_or(KeyValue::Blank, |cell| KeyValue::of(kind, cell))).collect())
        .collect();
    let mut of_key: HashMap<&[KeyValue], usize> = HashMap::new();
    let numbers: Vec<usize> = keys
        .iter()
        .map(|key| {
            let count = of_key.entry(key).or_insert(0);
            *count = count.saturating_add(1);
            *count
        })
        .collect();
    // A reader holds no entry of more than MAX_DATA_COLUMNS texts, so a key of that many columns has no room for the number.
    let room = key.len() < MAX_DATA_COLUMNS;
    rows.iter()
        .zip(&keys)
        .zip(numbers)
        .enumerate()
        .filter(|(at, _)| is_out(*at))
        .map(|(_, ((row, values), number))| {
            let mut entry: Vec<Arc<str>> =
                key.iter().map(|&(place, _)| Arc::from(row.get(place).and_then(|v| v.as_deref()).unwrap_or_default())).collect();
            if room && of_key.get(values.as_slice()).is_some_and(|&count| count > 1) {
                entry.push(Arc::from(number.to_string()));
            }
            entry
        })
        .collect()
}

/// The first column of the set's key that the file does not have, if there is one.
///
/// **A refresh of such a set changes nothing and says so**: without the column no row could be told apart, and every
/// link would be lost.
pub(crate) fn missing_key_column<'a>(set: &'a DataSet, gone: &[Arc<str>]) -> Option<&'a str> {
    let Key::Columns(named) = set.key() else { return None };
    named.iter().find(|identity| gone.contains(identity)).map(|identity| &**identity)
}

/// What the rows `new` of the file, each with one value for each column, are to the rows of the set.
///
/// With row order, the n-th row is row id n. With key columns, a row whose key values equal an old row's keeps that row's id, the first old row of a key going to the first new row of
/// it, and the others get the next ids. **A row id is never given again** to a row of a key set.
pub(crate) fn match_rows(set: &DataSet, new: Vec<Vec<Cell>>) -> Result<Matched, DataSetError> {
    match set.key() {
        Key::RowOrder => by_place(set, new),
        Key::Columns(_) => by_key(set, new),
    }
}

fn by_place(set: &DataSet, new: Vec<Vec<Cell>>) -> Result<Matched, DataSetError> {
    let old: HashSet<u32> = set.rows().iter().map(|r| r.id).collect();
    let mut rows = Vec::with_capacity(new.len());
    let mut added = Vec::new();
    let mut kept = 0_usize;
    for (place, values) in new.into_iter().enumerate() {
        let id = u32::try_from(place).ok().and_then(|p| p.checked_add(1)).ok_or(DataSetError::IdsExhausted)?;
        if old.contains(&id) {
            kept = kept.saturating_add(1);
        } else {
            added.push(id);
        }
        rows.push(Row { id, values: values.into_boxed_slice() });
    }
    Ok(Matched { rows, added, removed: old.len().saturating_sub(kept), repeated: HashSet::new() })
}

fn by_key(set: &DataSet, new: Vec<Vec<Cell>>) -> Result<Matched, DataSetError> {
    let keys: Vec<Vec<KeyValue>> = new.iter().map(|values| set.key_values(values).unwrap_or_default()).collect();
    let of_file: Vec<&[KeyValue]> = keys.iter().map(Vec::as_slice).collect();
    let of_set = set.rows().iter().map(|row| set.key_values(&row.values).unwrap_or_default()).collect();
    let mut old: HashMap<Vec<KeyValue>, VecDeque<u32>> = HashMap::with_capacity(set.rows().len());
    for (row, key) in set.rows().iter().zip(as_the_file_has_them(set, of_set, &of_file)) {
        old.entry(key).or_default().push_back(row.id);
    }
    let mut next = set.next_row_id();
    let mut rows = Vec::with_capacity(new.len());
    let mut added = Vec::new();
    let mut kept = 0_usize;
    // The ids that have each key among the new rows.
    let mut of_key: HashMap<Vec<KeyValue>, Vec<u32>> = HashMap::with_capacity(new.len());
    for (values, key) in new.into_iter().zip(keys) {
        let id = match old.get_mut(&key).and_then(VecDeque::pop_front) {
            Some(id) => {
                kept = kept.saturating_add(1);
                id
            }
            None => {
                let id = next;
                next = next.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
                added.push(id);
                id
            }
        };
        of_key.entry(key).or_default().push(id);
        rows.push(Row { id, values: values.into_boxed_slice() });
    }
    let repeated = of_key.into_values().filter(|ids| ids.len() > 1).flatten().collect();
    Ok(Matched { rows, added, removed: set.rows().len().saturating_sub(kept), repeated })
}

/// The rows of the set whose key values are those of row `row`, which are the rows a shape in conflict could be linked to: none when the set has no such row, or is
/// keyed by row order.
pub(crate) fn same_key(set: &DataSet, row: u32) -> Vec<u32> {
    let Some(wanted) = set.row(row).and_then(|r| set.key_values(&r.values)) else { return Vec::new() };
    set.rows().iter().filter(|r| set.key_values(&r.values).as_ref() == Some(&wanted)).map(|r| r.id).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/import/data_refresh/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/io/import/data_refresh/kani_proofs.rs"]
mod kani_proofs;
