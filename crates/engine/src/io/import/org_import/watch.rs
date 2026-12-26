//! What a running employee import tells the setup of File > New that watches it, and what it hears of its Stop and Cancel. A program's call has no window.

use std::sync::Arc;

use super::ID;
use crate::error::failed;
use crate::startup_wizard::Progress;
use crate::{Result, Session};

/// The fewest positions between two reports of the position on hand, or one in 100 of the positions when that is more: each report takes a lock.
const POSITIONS_PER_REPORT: usize = 10;

/// The words and the buttons of the setup that watches an import.
pub(super) struct Watch(Option<Arc<Progress>>);

impl Watch {
    /// The watch of the setup that `s` runs for, or of none.
    pub(super) fn new(s: &Session) -> Self {
        Self(s.wizard_progress.clone())
    }

    /// The employee file is being read, which Stop does not end.
    pub(super) fn reading(&self) {
        self.say("Reading the employees…", false);
    }

    /// The position after the `placed` ones, of `total`, comes, and Stop is offered. Said for the first position of a page and then at the fixed interval.
    pub(super) fn placing(&self, placed: usize, total: usize, first_on_page: bool) {
        if first_on_page || placed.is_multiple_of(POSITIONS_PER_REPORT.max(total / 100)) {
            self.say(&format!("Placing position {} of {total}…", placed.saturating_add(1)), true);
        }
    }

    /// Page `page` of `pages` is about to be laid out, which Stop does not end. A layout takes long, so a cancel asked for by now ends the import here.
    pub(super) fn laying_out(&self, page: usize, pages: usize) -> Result<()> {
        self.say(&format!("Laying out page {page} of {pages}…"), false);
        crate::fault::page_laying_out();
        self.still_wanted()
    }

    /// An error once the person has cancelled the setup: the import is thrown away.
    pub(super) fn still_wanted(&self) -> Result<()> {
        if self.0.as_ref().is_some_and(|progress| progress.cancelled()) {
            return Err(failed(ID, "employee import canceled"));
        }
        Ok(())
    }

    /// Whether the import ends where it is: Stop was asked for, and `placed` positions are on the drawing. The first position is always placed.
    pub(super) fn stops_after(&self, placed: usize) -> bool {
        placed > 0 && self.0.as_ref().is_some_and(|progress| progress.stop_requested())
    }

    fn say(&self, words: &str, can_stop: bool) {
        if let Some(progress) = &self.0 {
            progress.report(words, can_stop);
        }
    }
}
