//! What the card of the copies waits for from the page's store.

use std::cmp::Reverse;
use std::sync::mpsc::Receiver;

use super::answer_of;
use crate::files::recovery::Finished;
use crate::files::recovery::store::Record;
use crate::host::recovery_host::Kept;

/// The most rows that are made of a list, whatever the store gives.
const MOST_ROWS: usize = 256;

/// What the card of the copies waits for from the page's store.
pub(super) enum Asked {
    List(Receiver<Result<Vec<Kept>, String>>),
    /// The drawing of the row `record`.
    Read {
        record: Record,
        answer: Receiver<Result<Vec<u8>, String>>,
    },
}

impl Asked {
    /// The answer, none while it is still to come.
    pub(super) fn answer(&self) -> Option<Finished> {
        match self {
            Asked::List(answer) => answer_of(answer, Err).map(|kept| Finished::Scan(kept.map(rows))),
            Asked::Read { record, answer } => answer_of(answer, Err).map(|result| Finished::PageRead { record: record.clone(), result }),
        }
    }
}

/// The rows of the list, the newest first and those whose details cannot be read last.
fn rows(kept: Vec<Kept>) -> Vec<Record> {
    let mut rows: Vec<Record> = kept.into_iter().take(MOST_ROWS).map(Record::of_page).collect();
    rows.sort_by_cached_key(|row| Reverse(row.saved_at()));
    rows
}
