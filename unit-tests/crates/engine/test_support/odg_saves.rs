//! What the last `.odg` that this thread wrote took of each cap of a save: a count does not move with the load on the machine, as a time does.

use std::cell::RefCell;

use diacraft_odg::Written;
use diacraft_odg::limits::{MAX_ITEMS, MAX_WRITE_ATTRIBUTES, MAX_WRITE_BYTES, MAX_WRITE_EDITS, MAX_WRITE_MEMORY, MAX_WRITE_STEPS};

use crate::odgfile::flatten::MAX_STEPS;

thread_local! {
    static LAST: RefCell<Vec<Taken>> = const { RefCell::new(Vec::new()) };
}

/// What a save took of one thing that a cap bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    pub what: &'static str,
    pub used: u64,
    pub cap: u64,
}

/// An `.odg` was written on this thread, after a copy that took `steps`.
pub(crate) fn written(steps: u64, written: &Written) {
    let (work, items) = (&written.work, MAX_ITEMS as u64);
    let taken = [
        ("steps of the copy", steps, MAX_STEPS),
        ("bytes of parts scanned", work.scan_bytes, MAX_WRITE_BYTES),
        ("bytes copied", work.bytes_copied, MAX_WRITE_BYTES),
        ("bytes of start tags looked at", work.attribute_bytes, MAX_WRITE_BYTES),
        ("bytes looked through for a name given twice", work.checked_name_bytes, MAX_WRITE_BYTES),
        ("attributes written", work.attributes_written, MAX_WRITE_ATTRIBUTES as u64),
        ("edits of the parts", work.edits, MAX_WRITE_EDITS as u64),
        ("steps of the comparison", work.steps_used(), MAX_WRITE_STEPS),
        ("items of DiaCraft's data", work.tier2_items, items),
        ("items of the file read again", work.baseline_read.items, items),
        ("items of the drawing written", written.index.read_cost().items, items),
        ("bytes of memory estimated", work.estimated_memory, MAX_WRITE_MEMORY),
        // With what the engine holds beside the drawing that is written.
        ("bytes of memory held at once", work.most_held.saturating_add(MAX_WRITE_MEMORY.saturating_sub(work.memory_cap)), MAX_WRITE_MEMORY),
        // A drawing whose outlines may not fit a read is written once more to measure it: none for one whose outlines are its masters'.
        ("writes made to measure the outlines", work.outline_trials, 0),
    ];
    LAST.with(|last| *last.borrow_mut() = taken.map(|(what, used, cap)| Taken { what, used, cap }).to_vec());
}

/// What the last `.odg` that this thread wrote took: nothing when it wrote none since this was asked.
#[must_use]
pub fn take_last() -> Vec<Taken> {
    LAST.with(RefCell::take)
}
