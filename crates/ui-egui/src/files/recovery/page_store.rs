//! The recovery copies of a window in a page: what was asked of the page's store ([`RecoveryStore`]) and has not been answered, and what a frame does with the answers.
//!
//! The page has one thread, so nothing here waits: a frame takes the answers that have come, asks for the next thing and goes on. When a copy is made is `pace.rs`, which drawing's is next
//! `rounds.rs`, and what is written `page_store/writing.rs`.

mod asked;
mod ended;
mod going;
mod page_copy;
mod page_write;
mod step;
mod writing;

pub(super) use page_copy::PageCopy;

use asked::Asked;
use ended::Ended;
use going::Going;
use page_write::PageWrite;

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use diacraft_engine::guard::catch_panic;
use diacraft_engine::said;
use diacraft_engine::stencil::store::{LoadState, rows};
use egui::Context;

use super::store::Record;
use super::{CopyOf, Finished};
use crate::app::DiacraftApp;
use crate::host::recovery_host::RecoveryStore;

/// How soon a window that waits for the store looks again, where the store does not wake it.
const LOOK_AGAIN: Duration = Duration::from_millis(250);

/// What the window waits for from the store of its page, and what it knows of the store.
#[derive(Default)]
pub(super) struct PageStore {
    /// The list, or the drawing of a row: one at a time.
    asked: Option<Asked>,
    /// The writes under way, in the order they were asked for.
    writes: Vec<PageWrite>,
    /// The copies on their way out.
    going: Vec<Going>,
    /// Until when the window makes no copy, on its clock (`pace.rs`).
    rest: Duration,
    /// The store may not be used, which was said: nothing more is written in this visit.
    forbidden: bool,
}

impl PageStore {
    /// Whether an answer of the store is still to come.
    pub(super) fn is_waiting(&self) -> bool {
        self.asked.is_some() || !self.writes.is_empty() || !self.going.is_empty()
    }

    /// Whether the rows of the list can be pressed: nothing of a row is under way.
    pub(super) fn is_idle(&self) -> bool {
        self.asked.is_none() && !self.going.iter().any(Going::is_listed)
    }

    /// The answers that have come to the list, to a row that was opened and to copies that were taken away.
    fn answers(&mut self) -> Vec<Finished> {
        let mut finished = Vec::new();
        if let Some(answer) = self.asked.as_ref().and_then(Asked::answer) {
            self.asked = None;
            finished.push(answer);
        }
        for going in std::mem::take(&mut self.going) {
            match going.answer() {
                Ok(answer) => finished.extend(answer),
                Err(going) => self.going.push(going),
            }
        }
        finished
    }

    /// The writes that the store answered, each with what became of it. A store that is full is asked for its list, and its oldest copy is taken away, before a write counts as refused.
    fn ended_writes(&mut self, store: &dyn RecoveryStore) -> Vec<(PageWrite, Ended)> {
        let mut over = Vec::new();
        for mut write in std::mem::take(&mut self.writes) {
            match write.advance(store) {
                Some(ended) => over.push((write, ended)),
                None => self.writes.push(write),
            }
        }
        over
    }
}

impl DiacraftApp {
    /// What a frame does for the copies of a window in a page.
    pub(super) fn advance_page_copies(&mut self, ctx: &Context, store: &Arc<dyn RecoveryStore>) {
        for finished in self.recovery.pages.answers() {
            self.take_page_answer(finished);
        }
        self.take_ended_writes(store);
        self.rescan_when_due(ctx);
        // A drawing that this visit starts with, as one that a link brings, comes first: the card stands over it.
        let starts = self.starts_with_a_file() || self.opening_now().is_some();
        if self.recovery.scan && !starts && self.recovery.pages.is_idle() {
            if self.frames == 0 || rows::state() == LoadState::Loading {
                // The window is on the page before the page looks for copies, and so is the list of the stencils' shapes, which a copy is not read without.
                ctx.request_repaint_after(LOOK_AGAIN);
            } else {
                self.recovery.scan = false;
                self.recovery.pages.asked = Some(Asked::List(store.list()));
            }
        }
        self.write_due_page_copies(ctx, store);
        if self.recovery.pages.is_waiting() {
            ctx.request_repaint_after(LOOK_AGAIN);
        }
    }

    /// Takes an answer of the store. A copy that could not be read or taken away may be another page's by now, so the list is asked for again. Words that have no card to stand in are said in
    /// the status bar.
    fn take_page_answer(&mut self, finished: Finished) {
        let failed = matches!(finished, Finished::Discard { result: Err(_), .. } | Finished::PageRead { result: Err(_), .. });
        let listed = self.recovery.offers_open && matches!(finished, Finished::Scan(Ok(_)));
        self.recovery_finished(finished);
        self.recovery.scan |= failed;
        if (failed || listed)
            && !self.recovery.offers_open
            && let Some(words) = self.recovery.error.take()
        {
            self.set_notice(&words);
        }
    }

    /// Asks the store for the drawing of the row `record`, or to take the copy away.
    pub(super) fn ask_page(&mut self, store: &dyn RecoveryStore, record: Record, discard: bool) {
        let id = record.page_id();
        if discard {
            self.recovery.pages.going.push(Going::listed(id, store.discard(id)));
        } else {
            let answer = store.read(id);
            self.recovery.pages.asked = Some(Asked::Read { record, answer });
        }
    }

    /// Takes every copy of the list away.
    pub(super) fn discard_listed_page_copies(&mut self) {
        let Some(store) = self.recovery.page() else { return };
        for record in self.recovery.records.clone() {
            self.ask_page(&*store, record, true);
        }
    }

    /// The store gave the bytes of the copy `record`, or did not: its drawing is opened. A copy whose drawing does not open stays in the list, for another version of the program to open or a
    /// person to discard.
    pub(super) fn page_copy_read(&mut self, record: Record, result: Result<Vec<u8>, String>) {
        let bytes = match result {
            Ok(bytes) => bytes,
            Err(words) => {
                self.recovery.error = Some(words);
                return;
            }
        };
        let id = record.page_id().to_owned();
        match catch_panic(|| diacraft_engine::recovery::read_bytes(bytes)).unwrap_or_else(Err) {
            Ok(recovered) => self.open_recovered(record, None, recovered),
            Err(words) => self.recovery.error = Some(words),
        }
        if self.recovery.copy.page.id.as_deref() != Some(id.as_str())
            && let Some(store) = self.recovery.page()
        {
            store.release(&id);
        }
    }

    /// Lets the copy go that the page's store holds of `of`: it is offered no more from now on, and is then taken away.
    pub(super) fn let_page_copy_go(&mut self, of: &CopyOf) {
        let Some(store) = self.recovery.page() else { return };
        let Some(gone) = self.copy_of(of).and_then(|copy| copy.page.let_go()) else { return };
        store.retire(&gone);
        self.recovery.pages.going.push(Going::own(&gone, store.discard(&gone)));
        self.recovery.records.retain(|record| record.drawing != Path::new(&gone));
    }

    /// The page closes by an answer of the person's: the copies of the drawings that are saved, or were let go, go with it. The browser may end the page at any moment from now on. A page that is
    /// left through the browser's own question comes by here no more than one that dies, and its copies are offered again: the browser does not say what was meant.
    pub(crate) fn retire_page_copies_at_close(&mut self) {
        if self.recovery.page().is_none() {
            return;
        }
        for of in self.every_copied() {
            if self.ends_without_copy(&of) {
                self.retire_copies_of(&of);
            }
        }
    }
}

/// The answer on the channel `answer`, none while it is still to come. A channel that ended without one is a failure in words.
fn answer_of<T>(answer: &Receiver<T>, failed: impl FnOnce(String) -> T) -> Option<T> {
    match answer.try_recv() {
        Ok(answer) => Some(answer),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(failed(said!("the browser gave no answer").to_owned())),
    }
}
