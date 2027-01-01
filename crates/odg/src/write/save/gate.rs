//! **The memory gate of a save**: what a save holds at its peak, by its parts, what the drawing has grown by, and the refusal of a save that would hold more than it may.
//!
//! The parts are added, and never taken as the larger of two, because what a read frees is not given back to the system: its small allocations stay in the process's heap, and the buffers of the edit
//! come on top of them. Every sum stops at the largest number, so that no file and no index makes a gate that a save passes by an overflow.

use super::beside::Beside;
use crate::figures::Figures;
use crate::index::{ITEM_BYTES, ReadCost};
use crate::limits::Limits;
use crate::write::{CELL_ITEMS, NODE_ITEMS, WALK_BYTES, WriteError};
use crate::{LimitKind, OdgError};

/// What a save says that would hold more memory than it may. The engine knows the refusal by the words before the bracket ([`WriteError::is_past_room`]).
pub(in crate::write) const WORDS_TOO_MUCH_MEMORY: &str = "bytes of memory a save holds (the drawing and what the save reads of the file beside it)";

/// What a save holds of the model that the file reads as, beside the drawing, in bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::write) enum OldModel {
    /// All of it: the index does not hold the pages, so the file is read whole.
    #[default]
    Whole,
    /// What the read that lets go of the shapes keeps ([`super::thin_read`]).
    Thin {
        /// What stands beside the shapes: the styles, the masters, the sheets and the kept markup of the pages, and the pictures.
        beside: u64,
        /// What of that is held still when the read is done: the drawing that it gave, and its report.
        kept: u64,
        /// The little that is kept of each shape of the pages that the save before made or changed.
        bare: u64,
        /// The largest shape at the top level of a page, which is built whole before it is let go of.
        largest: u64,
    },
}

/// What a save holds at its peak, by its parts, in bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::write) struct Gate {
    /// The drawing as the read or the save that made the index weighed it. The pages that the index holds beside it are the drawing's own until it changes them. Those that it no longer shares are
    /// counted by the caller, who takes them off [`Limits::max_write_memory`]. Where the drawing itself was weighed and holds less ([`Beside::weighed`]), this is what it holds, with its growth.
    pub(in crate::write) model: u64,
    /// What the drawing has grown by since ([`growth`]).
    pub(in crate::write) grown: u64,
    /// What is held of the file's own model ([`OldModel`]).
    pub(in crate::write) old: u64,
    /// The tree that the read parses, and the parts that it inflates.
    pub(in crate::write) transient: u64,
    /// The walks over the shapes.
    pub(in crate::write) walks: u64,
    /// The bytes of the file.
    pub(in crate::write) file: u64,
    /// The bytes of its largest part.
    pub(in crate::write) part: u64,
    /// What the edit holds for what the drawing has grown by ([`Beside::plan`]).
    pub(in crate::write) plan: u64,
}

impl Gate {
    /// The parts of a save into a file whose read cost `cost`, with `beside` beside the models.
    pub(in crate::write) fn of(cost: &ReadCost, beside: &Beside) -> Gate {
        let counted = cost.model_bytes().saturating_add(beside.grown);
        // What the model itself weighs is the truer figure, and says no less than it holds. What it has grown by is in it.
        let (model, grown) = beside.weighed.filter(|weighed| *weighed < counted).map_or((cost.model_bytes(), beside.grown), |weighed| (weighed, 0));
        Gate {
            model,
            grown,
            old: bytes_of(beside.old, cost),
            transient: cost.transient_bytes(),
            walks: beside.shapes.saturating_mul(WALK_BYTES),
            file: beside.file,
            part: beside.part,
            plan: beside.plan(),
        }
    }

    /// All of them: the file and its largest part once for the read, and twice more for the edit.
    pub(in crate::write) fn bytes(&self) -> u64 {
        let files = self.file.saturating_mul(3).saturating_add(self.part.saturating_mul(3));
        [self.model, self.grown, self.old, self.transient, self.walks, self.plan].into_iter().fold(files, u64::saturating_add)
    }
}

/// The refusal of a save that would hold more memory than it may.
pub(crate) fn too_much_memory(limits: &Limits) -> WriteError {
    WriteError::Limit { what: WORDS_TOO_MUCH_MEMORY, max: limits.max_write_memory }
}

/// What the caller's model has grown by since the read that made it, in bytes of memory: the cells, shapes, nodes and bytes it holds now beyond
/// those the read's model held, the cells and shapes at what the reader charges for each, the nodes (rows, sections, kept attributes and kept
/// elements) at [`NODE_ITEMS`] and the text and the pictures at a byte a byte. A model that shrank grew by nothing.
pub(in crate::write) fn growth(now: &Figures, then: &Figures) -> u64 {
    let more = |a: u64, b: u64| a.saturating_sub(b);
    more(now.cells, then.cells)
        .saturating_mul(CELL_ITEMS * ITEM_BYTES)
        .saturating_add(more(now.shapes, then.shapes).saturating_mul(crate::read::cost::SHAPE as u64 * ITEM_BYTES))
        .saturating_add(more(now.nodes, then.nodes).saturating_mul(NODE_ITEMS * ITEM_BYTES))
        .saturating_add(more(now.text_bytes, then.text_bytes))
        .saturating_add(more(now.media_bytes, then.media_bytes))
}

/// Whether a save of a model that cost `cost` to read fits in the memory it may hold.
pub(in crate::write) fn check_memory(cost: &ReadCost, beside: &Beside, limits: &Limits) -> Result<(), WriteError> {
    if beside.holds(cost) > limits.max_write_memory { Err(too_much_memory(limits)) } else { Ok(()) }
}

/// The limits the file is read again under. A save whose estimate is past the memory it may hold is refused (`write_limit`) with nothing read.
///
/// For a read that keeps the shapes they are the caller's, with the items lowered to what is left of the memory once the caller's model and what its read held are taken from it, so that a file that
/// costs more than its index said is refused as it is read. A read that lets go of them is charged for each all the same, so no cap on its items bounds what it holds: it has the caller's, and what it
/// held is checked when it is done.
pub(in crate::write) fn save_limits(limits: &Limits, cost: &ReadCost, beside: &Beside) -> Result<Limits, WriteError> {
    check_memory(cost, beside, limits)?;
    if beside.old != OldModel::Whole {
        return Ok(limits.clone());
    }
    let gate = Gate::of(cost, beside);
    let held = [gate.grown, gate.transient, gate.file, gate.part].into_iter().fold(gate.model, u64::saturating_add);
    let room = limits.max_write_memory.saturating_sub(held).saturating_sub(beside.shapes.saturating_mul(WALK_BYTES));
    let items = usize::try_from(room / ITEM_BYTES).unwrap_or(usize::MAX);
    Ok(Limits { max_items: limits.max_items.min(items), ..limits.clone() })
}

/// What a read of the file again refused as: an item cap the save lowered is the save's memory limit, and any other is the reader's.
pub(in crate::write) fn baseline_error(e: OdgError, lowered: &Limits, limits: &Limits) -> WriteError {
    match e {
        OdgError::Limit { kind: LimitKind::Items, .. } if lowered.max_items < limits.max_items => too_much_memory(limits),
        other => WriteError::Original(other),
    }
}

/// The bytes held of a file's model of which `old` is held, where a read of the whole file cost `cost`.
fn bytes_of(old: OldModel, cost: &ReadCost) -> u64 {
    match old {
        OldModel::Whole => cost.model_bytes(),
        OldModel::Thin { beside, bare, largest, .. } => beside.saturating_add(bare).saturating_add(largest),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/gate/tests.rs"]
mod tests;
