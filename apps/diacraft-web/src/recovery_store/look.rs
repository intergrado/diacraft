//! A look at what the database holds, and at which of it a living page holds.

use std::sync::mpsc::Receiver;

use diacraft_ui_egui::StoreRefusal;

use super::limits::is_held_by_time;
use super::stored_copy::{DETAILS, DETAILS_FORM};
use super::{Desk, StoredCopy, poll};
use crate::browser_store::{MOST_LISTED, Record};

/// A look at the copies in the database. **The locks are asked for after the list has come**: a page asks for the lock of a new copy before it writes it, so a copy that is in the list and has no
/// lock then is held by nobody.
pub(super) struct Look {
    listed: Receiver<Listed>,
    /// The copies of the list, once it has come, and what the browser is asked about its locks.
    held: Option<(Vec<StoredCopy>, Receiver<Names>)>,
}

/// What the database answers a list.
type Listed = Result<Vec<(String, Record)>, StoreRefusal>;

/// What the browser answers about the locks that are held.
type Names = Result<Vec<String>, String>;

impl Look {
    pub(super) fn begin(desk: &Desk<'_>) -> Look {
        Look { listed: desk.database.list(DETAILS, MOST_LISTED, DETAILS_FORM), held: None }
    }

    /// The copies there are, `None` while an answer is still to come.
    pub(super) fn answer(&mut self, desk: &Desk<'_>) -> Option<Result<Vec<StoredCopy>, StoreRefusal>> {
        if self.held.is_none() {
            let copies = match poll(&self.listed, || Err(StoreRefusal::Failed(super::NO_ANSWER.to_owned())))? {
                Ok(records) => judged(records, desk),
                Err(refusal) => return Some(Err(refusal)),
            };
            if copies.is_empty() || !desk.page.has_locks() {
                return Some(Ok(copies));
            }
            self.held = Some((copies, desk.page.held()));
        }
        let (copies, held) = self.held.as_mut()?;
        let names = match poll(held, || Err(super::NO_ANSWER.to_owned()))? {
            Ok(names) => names,
            Err(why) => return Some(Err(StoreRefusal::Failed(why))),
        };
        let mut copies = std::mem::take(copies);
        copies.iter_mut().for_each(|copy| copy.held |= names.contains(&copy.id));
        Some(Ok(copies))
    }
}

/// The copies that `records` stand for, each with what this page knows of it without asking the browser.
fn judged(records: Vec<(String, Record)>, desk: &Desk<'_>) -> Vec<StoredCopy> {
    let (now, gone) = (desk.page.now(), desk.gone.ids());
    let by_time = !desk.page.has_locks();
    let copies = records.into_iter().filter_map(|(id, record)| StoredCopy::of_record(id, record));
    copies
        .map(|copy| StoredCopy {
            held: desk.own.contains_key(&copy.id) || (by_time && is_held_by_time(copy.written, now)),
            gone: gone.contains(&copy.id),
            ..copy
        })
        .collect()
}
