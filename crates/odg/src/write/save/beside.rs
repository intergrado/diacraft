//! What a save holds beside the drawing: the sizes the archive states and the index holds ([`Beside`]), and what it holds of the model that the file reads as ([`OldModel`]).

use diacraft_doc::Document;

use crate::figures::{self, Figures};
use crate::index::{ITEM_BYTES, ReadCost, ShapeIndex};
use crate::package::Opened;
use crate::read::parts::outliner::OUTLINE;
use crate::write::save::budget::beside;
use crate::write::save::gate::{Gate, OldModel};
use crate::write::{WriteOptions, WriteWork, growth};

/// The items that the names of a shape take in its outline, as an estimate.
const ITEMS_OF_A_NAME: u64 = 2;

/// The part of what a drawing has grown by that is kept above it for the edit, which was measured at half of that for a page of thousands of copies of one shape and at all of it for a garden of
/// outlines.
const PLAN_MARGIN: u64 = 4;

/// How many times the text that a save writes its plan holds until the save is done, of a save that writes every shape: 2.7 for both of those drawings.
const PLAN_TIMES: u64 = 3;

/// What a save holds beside the drawing, from sizes the archive states and the index holds, never from the reader's per-item figures alone
/// (a file of 250 shapes with a 1 MB attribute each, 189 MB and 16.6 million items, passed an estimate of items and nodes and
/// aborted the process at 2.75 GB in the edit, which holds the part several times over).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::write) struct Beside {
    /// The original's bytes, which the caller holds, and the same again for the package made, which is at most that and the edit.
    pub(in crate::write) file: u64,
    /// The largest part a save inflates (`content.xml`, `styles.xml` or `meta.xml`), by the size the archive states for it: the tree holds the
    /// text of a part that holds it, and the edit holds the part five times (inflated, scanned, the splice's output, the part replaced and the
    /// buffer it is deflated into).
    pub(in crate::write) part: u64,
    /// Shape elements the index holds, over all pages.
    pub(in crate::write) shapes: u64,
    /// What the caller's model has grown by since the read that made it (cells, shapes and text), counted from the model itself.
    pub(in crate::write) grown: u64,
    /// What is held of the model that the file reads as.
    pub(in crate::write) old: OldModel,
    /// What the caller's model holds, weighed from the model itself with each allocation once ([`crate::figures::held_bytes`]): the members of the copies of a shape share most of what a read charges and
    /// the figures count for each. `None` where the drawing is not asked for.
    pub(in crate::write) weighed: Option<u64>,
    /// What the edit holds for what the drawing has grown by, while it is made: the plan of each shape that is written, and the markup that says it, the shared things again for each shape.
    pub(in crate::write) plan: u64,
}

impl Beside {
    pub(in crate::write) fn of(bytes: &[u8], opened: &Opened<'_>, index: &ShapeIndex, grown: u64) -> Beside {
        let part = opened
            .archive
            .entries()
            .iter()
            .filter(|e| !e.folder && matches!(e.name.as_str(), "content.xml" | "styles.xml" | "meta.xml"))
            .map(|e| e.size)
            .max()
            .unwrap_or(0);
        let shapes = (0..index.pages()).filter_map(|at| index.page(at)).map(|p| u64::from(p.elements())).sum();
        Beside { file: bytes.len() as u64, part, shapes, grown, old: OldModel::Whole, weighed: None, plan: 0 }
    }

    /// What a save of a flat document holds beside the models: the document is the one part, which the tree holds the text of and the edit holds again.
    pub(in crate::write) fn flat(bytes: &[u8], index: &ShapeIndex, grown: u64) -> Beside {
        let shapes = (0..index.pages()).filter_map(|at| index.page(at)).map(|p| u64::from(p.elements())).sum();
        Beside { file: bytes.len() as u64, part: bytes.len() as u64, shapes, grown, old: OldModel::Whole, weighed: None, plan: 0 }
    }

    /// The same for the drawing `doc` of the figures `now`, which a read that cost `cost` gave and which has grown since: weighed, and with what the edit holds for what is new. (The pictures that a save
    /// adds are charged when they are put in.)
    pub(in crate::write) fn weighing(self, (doc, now): (&Document, &Figures), cost: &ReadCost) -> Beside {
        let new = growth(&Figures { media_bytes: 0, ..*now }, &cost.figures);
        Beside { weighed: Some(figures::held_bytes(doc)), plan: new.saturating_add(new / PLAN_MARGIN), ..self }
    }

    /// What a save holds at its peak ([`Gate`]): **the read of the file again** (the caller's model, what is held of the file's own, what that read holds beside it, the
    /// file, the text in the tree, and the walks), **and on top of it the edit**: the part twice (inflated, and spliced), and the package made
    /// twice (the parts deflated, and the package put together). The two are added and never taken as the larger of the two, because what the
    /// read frees is not given back to the system: a second model's small allocations stay in the process's heap (measured when the file was read whole: after that
    /// read was dropped the resident size was the same to the kibibyte, and the edit's buffers, each one its own mapping,
    /// came on top: a peak of 2.71 GB resident and 2.98 GB mapped, where the larger of the two would have said 2.52).
    ///
    /// **Or what a check of the file made holds, where that is more** ([`Beside::holds_in_a_check`]): a save that is made leaves the room to check it. A save that held the file's own model whole has
    /// let go of more than its check takes.
    pub(in crate::write) fn holds(&self, cost: &ReadCost) -> u64 {
        let in_a_check = if self.old == OldModel::Whole { 0 } else { self.holds_in_a_check(cost) };
        Gate::of(cost, self).bytes().max(in_a_check)
    }

    /// What is held while the file made is read again in parts to be checked ([`ReadBeside::in_parts`](super::read_beside::ReadBeside)), beside what the save holds still: the trees; what the file inflates
    /// to, which the drawing without its shapes may keep; twice that drawing, once as it was read and once more as it is read for the shapes, with an outline of each shape in it; and the largest shape
    /// with the shapes that are given with it.
    fn holds_in_a_check(&self, cost: &ReadCost) -> u64 {
        self.holds_after(cost).saturating_add(read_in_parts(cost, cost.figures.shapes))
    }

    /// What of that is held still when the save is made: the drawing, the file that the save went into and the one that it made. The file's own model, the read that gave it, the walks and the buffers of
    /// the edit are let go of.
    pub(in crate::write) fn holds_after(&self, cost: &ReadCost) -> u64 {
        let gate = Gate::of(cost, self);
        gate.model.saturating_add(gate.grown).saturating_add(gate.file.saturating_mul(2))
    }

    /// What of the peak is held still when the package is made and the save has yet to read it: the drawing, what is kept of the file's own model for the other writings of the save, the file and the
    /// walks. What the edit planned is told apart ([`WriteWork::let_go_of_the_edit`]).
    pub(in crate::write) fn holds_once_made(&self, cost: &ReadCost) -> u64 {
        let gate = Gate::of(cost, self);
        let old = if let OldModel::Thin { kept, bare, .. } = self.old { kept.saturating_add(bare) } else { gate.old };
        [gate.grown, old, gate.file, gate.walks].into_iter().fold(gate.model, u64::saturating_add)
    }
}

impl WriteWork {
    /// The bytes of memory that are left of those it may hold once the save is made, when it holds no more than the drawing and the files ([`WriteWork::held_after`]).
    pub fn room_after(&self) -> u64 {
        self.memory_cap.saturating_sub(self.held_after)
    }

    /// Takes the package as made, with `written` bytes of markup that say `planned` shapes: the read of the file that the save goes into has ended and the buffers of the edit are let go of, so what those
    /// took of the memory is there for the reads of what was made ([`WriteWork::end_the_reads`]). What was planned for the shapes is held until the save is done.
    pub(in crate::write) fn let_go_of_the_edit(&mut self, written: u64, planned: u64) {
        let all = u128::from(self.model_shapes.max(1));
        let plan = u128::from(written.saturating_mul(PLAN_TIMES)) * u128::from(planned).min(all) / all;
        let (plan, room) = (u64::try_from(plan).unwrap_or(u64::MAX), self.memory_room.saturating_add(self.room_let_go));
        self.note_held(room, plan);
        // A plan of more than there is leaves nothing for a read, and is given back as what it took.
        self.held_for_the_plan = plan.min(room);
        self.memory_room = self.room_of_a_read();
    }

    /// The checks of what was made have read it: what is left of the memory is said again beside the estimate, as another writing of the save starts from it.
    pub(in crate::write) fn end_the_reads(&mut self) {
        self.memory_room = self.memory_room.saturating_add(self.held_for_the_plan).saturating_sub(self.room_let_go);
    }

    /// The memory there is for a read of a file that the save made, once the edit is done.
    pub(in crate::write) fn room_of_a_read(&self) -> u64 {
        self.memory_room.saturating_add(self.room_let_go).saturating_sub(self.held_for_the_plan)
    }

    /// Counts what the save holds at once when `more` bytes come to what it holds with `room` bytes left ([`WriteWork::most_held`]).
    pub(in crate::write) fn note_held(&mut self, room: u64, more: u64) {
        self.most_held = self.most_held.max(self.memory_cap.saturating_sub(room).saturating_add(more));
    }

    /// Counts what a check of the file made holds, which `cost` a read of it cost, once the save is done.
    pub(in crate::write) fn note_check(&mut self, cost: &ReadCost) {
        self.most_held = self.most_held.max(self.held_after.saturating_add(read_in_parts(cost, self.model_shapes)));
    }
}

/// What a read in parts of a file of `shapes` shapes holds, where a read of all of it cost `cost`: see [`Beside::holds_in_a_check`].
fn read_in_parts(cost: &ReadCost, shapes: u64) -> u64 {
    let outlines = shapes.saturating_mul(OUTLINE as u64 + ITEMS_OF_A_NAME);
    let drawing = cost.items.saturating_sub(cost.shape_items).saturating_add(outlines).saturating_mul(2);
    let items = drawing.saturating_add(cost.largest_shape_items.saturating_mul(3));
    items.saturating_mul(ITEM_BYTES).saturating_add(cost.transient_bytes()).saturating_add(cost.inflated_bytes)
}

/// The options of a pass of a save that has another file of `first` bytes held beside it, which may hold less memory by twice that: the first pass's, for the second pass of a save that stamps
/// its words (the model writer's too), and the file saved into, for a pass that is given it in the lengths of the drawing.
pub(crate) fn beside_first(options: &WriteOptions, first: usize) -> WriteOptions {
    beside(options, first.saturating_mul(2), 0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/beside/tests.rs"]
mod tests;
