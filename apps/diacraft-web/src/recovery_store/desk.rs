//! What a job of the store works with.

use std::collections::BTreeMap;

use super::{Gone, Job, OwnCopy, PageSide};
use crate::browser_store::PageDatabase;

/// What a job of the store works with.
pub(super) struct Desk<'a> {
    pub(super) database: &'a dyn PageDatabase,
    pub(super) page: &'a dyn PageSide,
    pub(super) gone: &'a Gone,
    /// The copies this page holds, by id.
    pub(super) own: &'a mut BTreeMap<String, OwnCopy>,
    /// The ids that another page has taken, each with the one this page writes to in its place.
    pub(super) renamed: &'a mut BTreeMap<String, String>,
    /// The page is being hidden or left: a write waits for no answer.
    pub(super) leaving: bool,
    /// The jobs that this one has begun.
    pub(super) begun: Vec<Job>,
}

impl Desk<'_> {
    /// The id in the database of the copy that the window knows as `id`.
    pub(super) fn key(&self, id: &str) -> String {
        self.renamed.get(id).cloned().unwrap_or_else(|| id.to_owned())
    }

    /// Tells the page when the newest copy it holds was written.
    pub(super) fn show_newest(&self) {
        self.page.show_copy(self.own.values().filter_map(|copy| copy.since).max_by(f64::total_cmp));
    }

    /// Lets go of the locks `ids`.
    pub(super) fn release_all(&self, ids: &[String]) {
        ids.iter().for_each(|id| self.page.release(id));
    }
}
