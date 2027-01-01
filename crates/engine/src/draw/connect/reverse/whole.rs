//! A shape with a figure of its own turned over whole: its ends swap and its frame follows them, and no row, handle or connection point of it is written.

use std::collections::HashSet;

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellWrite, Document, SheetRef};

use super::own_words::{OwnWords, WordsEdit};
use super::{Ends, phases};
use crate::draw::Problem;
use crate::draw::connector_glue::route_followers;
use crate::draw::read::Reader;
use crate::draw::settle::settle_kept;
use crate::draw::shapedata::shape_at_mut;

/// A shape to turn over, with what was read of it before anything was written.
pub(super) struct Whole {
    pub(super) ends: Ends,
    /// Its words, none for a shape that has no words and no place for them.
    pub(super) words: Option<OwnWords>,
}

/// Turns over the shapes of `plans`: the ends swap, the frames follow, the words are set right in them, and the connectors glued to the shapes are routed again to where the points of the
/// figures are now. `before` is the drawing without the swap.
pub(super) fn turn_over(doc: &mut Document, before: &Document, page: u32, plans: &[Whole]) -> Result<(), Problem> {
    let ids: HashSet<u32> = plans.iter().map(|plan| plan.ends.id).collect();
    phases::swap_ends(doc, page, plans.iter().map(|plan| &plan.ends), &ids)?;
    let words: Vec<(&Ends, Vec<WordsEdit>)> = {
        let reader = Reader::new(doc);
        plans.iter().filter_map(|plan| Some((&plan.ends, plan.words.as_ref()?.edits(&reader, &plan.ends)))).collect()
    };
    set_words(doc, page, words)?;
    route_followers(doc, before, page, &ids)
}

/// Makes the edits of the words, and works out what reads the cells they are of.
fn set_words(doc: &mut Document, page: u32, words: Vec<(&Ends, Vec<WordsEdit>)>) -> Result<(), Problem> {
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    let mut only_if_read = true;
    for (ends, edits) in words {
        changed.extend(edits.iter().map(|edit| (ends.sheet.clone(), edit.addr().clone())));
        for edit in edits {
            match edit {
                WordsEdit::Write(write) => writes.push((ends.sheet.clone(), write)),
                WordsEdit::GiveBack(addr) => {
                    // The formula that the cell has from its master now is worked out for the shape, whether anything reads the cell or not.
                    only_if_read = false;
                    let shape = shape_at_mut(doc, &ends.at).ok_or_else(|| Problem::failed("the shape went away"))?;
                    shape.counted_sheet().remove_cell(&addr);
                }
            }
        }
    }
    if changed.is_empty() {
        return Ok(());
    }
    if !writes.is_empty() {
        // A cell that a `GUARD` pins stays as it is, and the edit goes on.
        doc.write_batch(writes)?;
    }
    settle_kept(doc, page, &Changes { cells: changed.clone(), only_if_read, ..Changes::default() })?;
    crate::draw::fields::refresh_changed(doc, page, &changed);
    Ok(())
}
