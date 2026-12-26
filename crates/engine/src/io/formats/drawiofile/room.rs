//! The part of an import reservation left after the live input. The model and the routing snapshots share allocations. The evaluator's existing
//! byte charges share what these versions leave, including when two readers are alive at once. The model is counted at the engine's recalc and route
//! boundaries and before adoption. Inactive reader-index entries keep their existing cache cap. Route, jump and label work vectors and allocator overhead
//! have no separate charge here. These are accounting limits, not a measurement of process memory. [`Room::finish_fits`] looks for the evaluator's room before any page is worked out, from an estimate
//! of its memo that is kept under what it holds; the charges above are what refuse the rest, as the evaluator takes it. [`work_out`] works a page out in parts where the room is short for the whole.

mod live;
mod snapshot;

pub(crate) use snapshot::Snapshot;

pub(crate) use live::observe;

use crate::threads::Replaced;
use live::Live;
use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use diacraft_calc::rules::{KEY_BYTES, MEMO_ENTRY_BYTES};
use diacraft_calc::{Budget, CommitReport, ScratchAllowance};
use diacraft_doc::{Document, Page};
use diacraft_sheetxml::model::{grown, held_bytes_of};

/// The least a page is worked out at once in, a number of ours: the memo of 50,000 cells, which some 2,000 shapes of a diagram have. Each part lists the shapes of its page again where a formula
/// names one, so smaller parts would cost more than they save.
const LEAST_AT_ONCE: u64 = 50_000 * (KEY_BYTES + MEMO_ENTRY_BYTES);

/// How much of the room that is left a part of a page is estimated at: one in this many. The evaluator holds more than the estimate, up to two and a half times for connectors that read the shapes of
/// other parts, and the values a part writes make the model grow.
const SHARE_AT_ONCE: u64 = 4;

thread_local! {
    static CURRENT: RefCell<Option<Arc<Room>>> = const { RefCell::new(None) };
}

/// What the read may give its evaluators while the import is being finished.
#[derive(Debug)]
pub(crate) struct Room(Mutex<Live>);

impl Room {
    pub(crate) fn new(doc: &Document, limit: u64) -> Option<Arc<Self>> {
        let model = held_bytes_of([doc], limit);
        (model <= limit).then(|| {
            Arc::new(Self(Mutex::new(Live { limit, current: doc.clone(), snapshots: Vec::new(), model, exact: true, scratch: 0, refused: false })))
        })
    }

    fn lock(&self) -> MutexGuard<'_, Live> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn enter<T>(self: &Arc<Self>, run: impl FnOnce() -> T) -> T {
        let _replaced = Replaced::enter(&CURRENT, Some(Arc::clone(self)));
        diacraft_calc::with_scratch_allowance(self.clone(), run)
    }

    /// How many bytes of memo, by the estimate, a page is worked out at once in, in the room that is left now ([`part_in`]).
    pub(crate) fn at_once(&self) -> u64 {
        let live = self.lock();
        part_in(live.limit.saturating_sub(live.model).saturating_sub(live.scratch))
    }

    /// Whether the working out of the drawing could hold its memo beside the model, found before any page is worked out (`diacraft_calc::commit_scratch_estimate`): the pages are worked out one after
    /// another, in parts of `at_once` bytes, and each part lets go what it held, so the finish needs the model and the most one part asks: a page of less than that is one part, and a shape of
    /// more. The estimate is under what the commit holds, so a drawing this refuses is one the finish would have refused half way, and one it lets by is held to the room as the evaluator's own
    /// charges are.
    pub(crate) fn finish_fits(&self, doc: &Document, at_once: u64) -> bool {
        let part = |page: &Arc<Page>| diacraft_calc::largest_part_estimate(doc, page.id, at_once);
        let most = doc.pages.iter().map(part).max().unwrap_or(0);
        let live = self.lock();
        scratch_room(live.limit, live.scratch, most).is_some_and(|(_, model_limit)| live.model <= model_limit)
    }

    pub(crate) fn accepted(&self, doc: &Document) -> bool {
        let mut live = self.lock();
        live.observe(doc);
        !live.refused
    }
}

impl ScratchAllowance for Room {
    fn try_hold(&self, bytes: u64) -> bool {
        let mut live = self.lock();
        if let Some(next) = live.admitted_scratch(bytes) {
            live.scratch = next;
            true
        } else {
            live.refused = true;
            false
        }
    }

    fn release(&self, bytes: u64) {
        let mut live = self.lock();
        live.scratch = live.scratch.saturating_sub(bytes);
    }
}

/// Works out the page `page` of `doc` within `budget` for the import whose room is entered: whole, or some of its shapes at a time where that room is short for the page ([`Room::at_once`]). The model
/// is counted again when each part is written. A report that says the memory ran out is of an import that is refused.
pub(crate) fn work_out(doc: &mut Document, page: u32, budget: &Budget) -> CommitReport {
    let at_once = CURRENT.with_borrow(|room| room.as_ref().map_or(u64::MAX, |room| room.at_once()));
    diacraft_calc::commit_page_in_parts(doc, page, budget, crate::measure::eval_options(), at_once, &mut |doc, _| observe(doc).is_ok())
}

/// The bytes of memo, by the estimate, that a page is worked out at once in where `left` bytes are free: a share of them, and [`LEAST_AT_ONCE`] at the least, which may be more than there is.
pub(crate) fn part_in(left: u64) -> u64 {
    (left / SHARE_AT_ONCE).max(LEAST_AT_ONCE)
}

/// A proposed additional hold and what it would leave for all live model versions. Neither an overflowing sum nor a short allowance fits.
fn scratch_room(limit: u64, held: u64, additional: u64) -> Option<(u64, u64)> {
    let scratch = held.checked_add(additional)?;
    Some((scratch, limit.checked_sub(scratch)?))
}

pub(crate) fn snapshot(doc: &Document) -> Option<Snapshot> {
    CURRENT.with_borrow(|room| {
        let room = room.as_ref()?;
        let mut live = room.lock();
        let added = grown(&live.current, doc, u64::MAX).bytes;
        live.model = live.model.saturating_add(added);
        live.exact &= added == 0;
        live.snapshots.push(doc.clone());
        if live.admitted_scratch(0).is_none() {
            live.refused = true;
        }
        Some(Snapshot(Arc::clone(room)))
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/room/probes.rs"]
pub(crate) mod probes;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/room/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/formats/drawiofile/room/kani_proofs.rs"]
mod kani_proofs;
