//! **The one read of the file that a save goes into**, shared by every writing of the save, which lets go of each shape that the index holds for it.
//!
//! The index holds each page beside the drawing ([`crate::HeldPage`]), so the file is read again for its numbering, its styles and what stands beside the shapes. A page as it was read is
//! compared as the index holds it: a shape of it that the drawing still shares is passed over ([`Scope::Skip`]), and any other is built for what it tells the index and let go of
//! ([`Scope::Note`]). A page that the save before made or changed is compared as that save had it, and little is kept of each of its shapes ([`Scope::Bare`]). **A file whose index does not
//! hold every page is read whole.**
//!
//! [`Scope::Skip`]: crate::read::scope::Scope::Skip
//! [`Scope::Note`]: crate::read::scope::Scope::Note
//! [`Scope::Bare`]: crate::read::scope::Scope::Bare

mod asked;

pub(in crate::write) use asked::WORDS_OTHER_ELEMENTS;

use std::fmt;
use std::sync::Arc;

use asked::{holds_every_page, pages_by_id, places_asked};
use diacraft_doc::Document;

use super::bare_shape;
use super::beside::Beside;
use super::counted_read::{read_old, read_old_by};
use super::gate::{OldModel, baseline_error, check_memory, growth, save_limits};
use super::written::Saved;
use crate::ext::connects::{self, KeptGlue};
use crate::figures::{self, Figures, Weight};
use crate::index::{ITEM_BYTES, ShapeIndex};
use crate::members::{delmarkers, from_master, given};
use crate::write::{WriteError, WriteWork, Written};
use crate::{Form, FromMaster, Limits, OriginalPackage, ReadCost, ReadReport, ReadWork};

/// The file that a save goes into, as its one read gave it.
pub(crate) struct OldFile {
    /// The drawing of the file in the form the comparison asks for: without its deleted-member markers and the connections that no element says, its groups under the names the file has for them.
    pub(in crate::write) doc: Arc<Document>,
    pub(in crate::write) report: Arc<ReadReport>,
    /// What a read of the whole file costs, the shapes that this one let go of or passed over among it.
    pub(in crate::write) cost: ReadCost,
    /// What is held of the file's model while the save is made.
    kept: OldModel,
    /// What the save was taken to hold before the file was read ([`Beside::holds`]): every writing of the save leaves it that room, whichever of them read the file.
    estimated: u64,
    /// What the read cost, with the items of [`OldFile::cost`].
    read: ReadWork,
    del_markers: Arc<delmarkers::Markers>,
    given: Arc<given::Given>,
    from_master: FromMaster,
    kept_glue: Option<Arc<KeptGlue>>,
    flat: bool,
}

impl OldFile {
    /// Reads the file `original` that `doc` is saved into, or gives what the first writing of the save read, holds it to the memory the save may hold, `beside` counted with it, and tells `work`
    /// what the file says of itself.
    pub(in crate::write) fn of(
        doc: &Document,
        original: &OriginalPackage<'_>,
        beside: Beside,
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<Arc<OldFile>, WriteError> {
        work.memory_cap = limits.max_write_memory;
        let old = match work.old_file.clone() {
            Some(old) => old,
            None => {
                // The drawing is alive while the file is read again, so the read is charged against what the drawing holds: a save whose estimate is past the memory it may hold is refused here.
                let cost = original.index.read_cost();
                let expected = Beside { old: expected(doc, original.index), ..beside };
                work.estimated_memory = expected.holds(cost);
                let lowered = save_limits(limits, cost, &expected)?;
                let old = Arc::new(read(doc, original, (&lowered, limits), &expected, work)?);
                work.old_file = Some(Arc::clone(&old));
                old
            }
        };
        // The index the caller passed may have said less than the file costs: what the read cost is checked again, now that it is known.
        let known = Beside { old: old.kept, ..beside };
        work.estimated_memory = old.estimated.max(known.holds(&old.cost));
        work.held_after = known.holds_after(&old.cost);
        work.stays_of_the_made = known.stays_of_the_made();
        check_memory(&old.cost, &known, limits)?;
        work.memory_room = limits.max_write_memory.saturating_sub(work.estimated_memory);
        // The first writing may have been taken to hold more than this one may, so what the reads are given is counted from the memory there is.
        work.room_let_go = limits.max_write_memory.saturating_sub(known.holds_once_made(&old.cost)).saturating_sub(work.memory_room);
        work.held_for_the_plan = 0;
        (work.edit, work.without_pictures) = (known.the_edit(), 0);
        work.note_held(work.memory_room, 0);
        work.set_tree_room(&old.cost, limits);
        old.tell(work);
        Ok(old)
    }

    /// Tells `work` what the file says of itself.
    fn tell(&self, work: &mut WriteWork) {
        work.base_del_markers = Arc::clone(&self.del_markers);
        work.base_from_master = Arc::clone(&self.from_master);
        work.base_kept_glue.clone_from(&self.kept_glue);
        if !self.flat {
            work.base_given = Arc::clone(&self.given);
            work.file_styles.clone_from(&self.report.native.styles);
        }
        work.undeclared.clone_from(&self.report.undeclared);
        work.of_older_program = self.report.of_older_program;
        work.fixed_unstated_letters = self.report.fixed_unstated_letters;
        work.generator_writes_tenths = self.report.generator_writes_tenths;
        work.take_markup_layers(&self.report.native);
        work.baseline_read = self.read;
    }
}

/// What the file holds is not printed with the work of a save.
impl fmt::Debug for OldFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OldFile").field("cost", &self.cost).field("kept", &self.kept).finish_non_exhaustive()
    }
}

/// Makes `save`, whose writings share one read of the file they go into. What it gave is let go of with the save, and no other save is given it.
pub(crate) fn for_one_save_boxed(work: &mut WriteWork, save: impl FnOnce(&mut WriteWork) -> Saved) -> Saved {
    work.old_file = None;
    let written = save(work);
    work.old_file = None;
    written.map(|mut written| {
        written.work.old_file = None;
        written
    })
}

/// [`for_one_save_boxed`] for a step that gives the `Written` by value, as the model writer's splices do.
pub(crate) fn for_one_save(work: &mut WriteWork, save: impl FnOnce(&mut WriteWork) -> Result<Written, WriteError>) -> Result<Written, WriteError> {
    for_one_save_boxed(work, |work| save(work).map(Box::new)).map(|written| *written)
}

/// The read of the file within `lowered`, which `limits` were lowered to, held to the memory with `beside` counted, and what the comparison and the writer ask of it.
fn read(
    doc: &Document,
    original: &OriginalPackage<'_>,
    (lowered, limits): (&Limits, &Limits),
    beside: &Beside,
    work: &mut WriteWork,
) -> Result<OldFile, WriteError> {
    let flat = Form::of(original.bytes) == Form::Flat;
    let asked = asked::Asked::of(doc, original.index);
    let whole = asked.is_whole();
    let gave = if whole {
        read_old(original.bytes, lowered, work)
    } else {
        read_old_by(original.bytes, lowered, &|source, ordinal| asked.scope(source, ordinal), work)
    };
    let (mut baseline, mut report) = gave.map_err(|e| baseline_error(e, lowered, limits))?;
    let mut cost = report.work.cost();
    let mut kept = OldModel::Whole;
    if whole {
        // The members a group leaves to its master are taken out as they are of the drawing: one that has no master to be put back by is in neither, and its element stays as the file has it.
        from_master::take_out(&mut baseline, &mut report.index);
    } else {
        let beside_the_shapes = bytes_beside_the_shapes(&cost);
        kept = OldModel::Thin {
            beside: beside_the_shapes,
            kept: beside_the_shapes.min(figures::held_bytes(&baseline).saturating_add(figures::held_by_a_report(&report))),
            bare: asked.bare_bytes(&baseline, &report.index),
            largest: cost.largest_shape_items.saturating_mul(ITEM_BYTES),
        };
        // A file that costs more than the index said is refused for that, before the two are held against each other.
        check_memory(&cost, &Beside { old: kept, ..*beside }, limits)?;
        cost = asked.complete(&mut baseline, &mut report.index, cost, original.index.read_cost())?;
    }
    // The shapes of the file for members that a group leaves to its master are among its members, as the save puts them into the drawing.
    let (with_them, _) = from_master::put_back(&baseline, Some(&report.index), &FromMaster::default());
    let baseline = with_them.unwrap_or(baseline);
    // The markers the file's data gave the drawing read are taken out of it as they are of the model.
    let (baseline, del_markers) = delmarkers::take(&baseline).unwrap_or_else(|| (baseline, delmarkers::Markers::default()));
    // And its groups are put under the names the file holds them by, as the model's are. (A flat drawing has no place for another name.)
    let (renamed, given) = if flat { Default::default() } else { given::take(&baseline, Some(&report.index), &Default::default()) };
    let baseline = connects::take_of_file(renamed.unwrap_or(baseline), work);
    if !flat {
        connects::take_as_saved(&baseline, original.index, work);
    }
    let read = ReadWork {
        items: cost.items,
        media_bytes: cost.media_bytes,
        shape_items: cost.shape_items,
        largest_shape_items: cost.largest_shape_items,
        shape_figures: cost.shape_figures,
        tree_nodes: cost.tree_nodes,
        ..report.work
    };
    Ok(OldFile {
        doc: Arc::new(baseline),
        from_master: from_master::of_file(&report.index, original.index),
        report: Arc::new(report),
        cost,
        kept,
        estimated: beside.holds(original.index.read_cost()),
        read,
        del_markers: Arc::new(del_markers),
        given: Arc::new(given),
        kept_glue: work.base_kept_glue.clone(),
        flat,
    })
}

/// What a save of `doc` will hold of the model of the file that `index` goes with, as the index says it before the file is read.
fn expected(doc: &Document, index: &ShapeIndex) -> OldModel {
    if !holds_every_page(index) {
        return OldModel::Whole;
    }
    let (cost, drawn) = (index.read_cost(), pages_by_id(doc));
    let (mut bare, mut largest) = (0u64, cost.largest_shape_items.saturating_mul(ITEM_BYTES));
    for (entry, page) in (0..index.pages()).filter_map(|at| index.page(at)).filter_map(|entry| Some((entry, entry.saved()?))) {
        let places = places_asked(page, entry.page_id().and_then(|id| drawn.get(&id).copied()));
        bare = bare.saturating_add(bare_shape::weight(page, places));
        let weights = page.shapes.iter().map(|shape| growth(&figures::of_shapes([shape]), &Figures::default()));
        largest = largest.max(weights.max().unwrap_or(0));
    }
    let beside = bytes_beside_the_shapes(cost);
    OldModel::Thin { beside, kept: beside.min(likely_kept(doc, index)), bare, largest }
}

/// What is likely to stay of the read of the file but for the shapes: what the drawing holds beside its own, which it was read from, and the index, with a quarter above them for what else the report of
/// the read holds. The read says what it is.
fn likely_kept(doc: &Document, index: &ShapeIndex) -> u64 {
    let mut entries = Weight::default();
    index.weigh(&mut entries);
    let held = figures::held_beside_the_shapes(doc).saturating_add(entries.bytes());
    held.saturating_add(held / 4)
}

/// What a read that cost `cost` holds beside the shapes it lets go of.
fn bytes_beside_the_shapes(cost: &ReadCost) -> u64 {
    cost.items.saturating_sub(cost.shape_items).saturating_mul(ITEM_BYTES).saturating_add(cost.media_bytes)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/thin_read/tests.rs"]
mod tests;
