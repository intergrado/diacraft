//! A write of a drawing whose outlines may be more than a read of its file takes: measured by a write and a read of it where a count alone cannot tell.

use std::sync::Arc;

use diacraft_doc::Document;

use super::budget;
use super::written::Saved;
use crate::write::{WriteError, WriteOptions, WriteWork, Written, splice_into};
use crate::{Form, Limits, OriginalPackage};

impl WriteWork {
    /// Takes from `attempt`, a write that started from a copy of this work, what it used of what the caps bound and the reads it made, so that the caps and the counts hold over all the writes of one save. What says how the
    /// output was made stays as it was.
    pub(crate) fn carry_consumed(&mut self, attempt: &WriteWork) {
        self.package = attempt.package;
        self.old_reads = attempt.old_reads;
        self.shapes_from_the_file = attempt.shapes_from_the_file;
        self.whole_reads_made = attempt.whole_reads_made;
        self.shapes_from_made = attempt.shapes_from_made;
        self.scan_bytes = attempt.scan_bytes;
        self.attribute_bytes = attempt.attribute_bytes;
        self.checked_name_bytes = attempt.checked_name_bytes;
        self.bytes_copied = attempt.bytes_copied;
        self.shapes_compared = attempt.shapes_compared;
        self.cells_compared = attempt.cells_compared;
        self.shadows_compared = attempt.shadows_compared;
        self.scope_steps = attempt.scope_steps;
        self.page_steps = attempt.page_steps;
        self.attributes_written = attempt.attributes_written;
        self.tier2_items = attempt.tier2_items;
        self.outline_trials = attempt.outline_trials;
        self.outline_reads = attempt.outline_reads;
        self.format_reads = attempt.format_reads;
        self.member_reads = attempt.member_reads;
        self.reread_inflated = attempt.reread_inflated;
        self.most_held = self.most_held.max(attempt.most_held);
        self.old_file.clone_from(&attempt.old_file);
    }

    /// Goes back to the counts `start`, keeping what was used of the caps and the reads made since, and leaves in `start` what the counts were. Swapped and out of line: no copy of the counts stands in a
    /// frame of a step.
    #[inline(never)]
    pub(crate) fn go_back_to(&mut self, start: &mut Self) {
        std::mem::swap(self, start);
        self.carry_consumed(start);
    }
}

/// [`splice_into`] with the polyline outlines a read of the file cannot take written as rectangles ([`budget`]). A drawing whose outlines surely fit is written once; when that write is
/// refused all the same, for what a save may take, it is measured. Any other is measured first ([`measured_as_it_is`], [`measured`]). A caller that already measured the drawing (the model writer's second pass) says
/// so in [`WriteWork::outline_known`].
pub(in crate::write) fn write_within_a_read(doc: &Document, original: &OriginalPackage<'_>, options: &WriteOptions, work: &mut WriteWork) -> Saved {
    if let Some(over) = work.outline_known.take() {
        work.outline_over = over;
        return splice_into(doc, original, options, work);
    }
    work.outline_over = Arc::default();
    let form = options.form.unwrap_or_else(|| Form::of(original.bytes));
    let shapes = budget::polylines_to_read(doc, form);
    if shapes.is_empty() {
        return splice_into(doc, original, options, work);
    }
    // The model writer's own package holds nothing of the drawing, so its read counted none of it.
    let counted = || !work.model_path && budget::surely_fits_the_file(doc, original.index.read_cost(), &shapes, &options.limits);
    if budget::surely_fits(doc, &shapes, &options.limits) || counted() {
        let mut before = work.boxed();
        match splice_into(doc, original, options, work) {
            // The cheap count was short for this drawing (a read takes more items, or the save more memory, than it said): it is measured as any drawing above it is, with what this write used of the
            // caps used.
            Err(e) if budget::past_what_a_save_may_take(&e) => {
                work.go_back_to(&mut before);
            }
            result => return result,
        }
    } else if budget::are_few(&shapes, &options.limits)
        && let Some(written) = measured_as_it_is(doc, original, options, work)?
    {
        return Ok(written);
    }
    measured(doc, original, options, work, &shapes)
}

/// The drawing written with its outlines, for outlines that are few beside the drawing, which a file of rectangles would tell no more of. The file fits when the save has read it to its end already, for
/// the places of its members or for its checks, and is else read for that. `None` where it does not fit, or no read can be made, with what the attempt took of the caps counted.
fn measured_as_it_is(
    doc: &Document,
    original: &OriginalPackage<'_>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<Option<Box<Written>>, WriteError> {
    let mut before = work.boxed();
    match splice_into(doc, original, options, work) {
        Ok(mut written) if is_known_to_read(&options.limits, work) || budget::items_of_a_read(&written.bytes, &options.limits, work).is_some() => {
            work.say_on(&mut written);
            return Ok(Some(written));
        }
        Err(e) if !budget::past_what_a_save_may_take(&e) => return Err(e),
        _ => {}
    }
    work.go_back_to(&mut before);
    Ok(None)
}

/// Whether a read of the file that the write under way made came to its end, with room for the places of the members that were written on their styles since.
fn is_known_to_read(limits: &Limits, work: &WriteWork) -> bool {
    work.items_of_made.is_some_and(|items| items <= limits.max_items.saturating_sub(limits.max_items / 64) as u64)
}

/// The drawing written first with every polyline outline a rectangle, that file read to learn what the drawing itself takes, and written again with the outlines that fit beside it. A file of
/// rectangles the read cannot take (the drawing alone is past it) is refused as it was before the polylines were written. A second write refused by a limit of the save, or whose file a read refuses,
/// gives the rectangles, and so does a measure that cannot be made. The writes and the read share the caps of one save.
fn measured(doc: &Document, original: &OriginalPackage<'_>, options: &WriteOptions, work: &mut WriteWork, shapes: &[budget::Polyline]) -> Saved {
    let limits = &options.limits;
    let all = budget::past(shapes, 0);
    let mut trial = work.boxed();
    trial.outline_over = Arc::new(all.clone());
    trial.outline_trials = trial.outline_trials.saturating_add(1);
    let mut rectangles = splice_into(doc, original, options, &mut trial)?;
    let over = match budget::items_of_a_read(&rectangles.bytes, limits, &mut trial) {
        Some(items) => budget::past_the_room(shapes, limits, items),
        None => all.clone(),
    };
    if over == all {
        std::mem::swap(work, &mut trial);
        work.say_on(&mut rectangles);
        return Ok(rectangles);
    }
    work.carry_consumed(&trial);
    work.outline_over = Arc::new(over);
    // The rectangles stay held beside the second write, in case it is refused.
    let held = budget::beside(options, rectangles.bytes.len(), trial.model_shapes);
    match splice_into(doc, original, &held, work) {
        Err(e) if budget::past_what_a_save_may_take(&e) => {
            trial.carry_consumed(work);
            std::mem::swap(work, &mut trial);
            work.say_on(&mut rectangles);
            Ok(rectangles)
        }
        result => result,
    }
}
