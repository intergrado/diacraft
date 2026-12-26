//! What the connectors of a shape do when the rows of its `Connection` section are changed by something other than a halving: a master that was edited and put back gives its instances its
//! new rows, and the points they were glued to are other rows now, or no row.
//!
//! The ends glued to a row that is gone are glued to the whole shape, as a halving glues the ends of the points it takes off a shape that keeps none; the references to a row that only moved
//! (a row before it went) are renumbered, in the formulas of the page and in the `Connect` rows, by the same code a halving renumbers them with, counted in the same [`ScanWork`].

use std::collections::HashSet;

use diacraft_doc::Document;

use super::edit::{EndChoice, glue_to_whole, which_of};
use crate::draw::conn_refs::{RowMap, ScanWork, index_of, renumber_connects, renumber_page};
use crate::draw::{Problem, page_index};

/// The ends of connectors on `page` that are glued to the rows `lost` of the shape `shape`, as the choices that put them on the whole shape.
fn ends_on(doc: &Document, page: u32, shape: u32, lost: &HashSet<u32>) -> Vec<EndChoice> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    let mut choices = Vec::new();
    for c in p.connects.iter() {
        let Some(row) = c.to_part.and_then(index_of) else { continue };
        if c.to_sheet != shape || !lost.contains(&row) {
            continue;
        }
        let Some(which) = which_of(c.from_cell.as_deref()) else { continue };
        let at = page_index::find_shape(doc, page, c.from_sheet);
        choices.push(EndChoice { connector: c.from_sheet, at, which, from: row, to: None });
    }
    choices
}

/// A refusal of the renumbering in the words of an update: the code is a halving's too, and says so.
fn reworded(problem: Problem) -> Problem {
    let said = problem.message.strip_prefix("halving would remove the last connection point of shape ");
    match said.and_then(|rest| rest.strip_suffix(" names")).and_then(|rest| rest.split_once(", which ")) {
        Some((shape, named_by)) => {
            Problem::failed(format!("the update would remove the last connection point of shape {shape}, which {named_by} names"))
        }
        None => problem,
    }
}

/// Makes the connectors of `shape` on `page` follow what became of its `Connection` rows (`map`): the ends glued to the rows `lost` go on the whole shape first, so that nothing names a row
/// that has no successor, and then what names a row that moved is renumbered. A map that moves nothing and loses nothing does nothing. → the ends put on the whole shape.
pub(crate) fn follow_rows(doc: &mut Document, page: u32, shape: u32, map: &RowMap, lost: &[u32], work: &mut ScanWork) -> Result<usize, Problem> {
    if map.is_identity() {
        return Ok(0);
    }
    let lost: HashSet<u32> = lost.iter().copied().collect();
    let choices = ends_on(doc, page, shape, &lost);
    glue_to_whole(doc, page, shape, &choices)?;
    renumber_page(doc, page, shape, map, work).map_err(reworded)?;
    renumber_connects(doc, page, shape, map, work).map_err(reworded)?;
    Ok(choices.len())
}

/// The shapes of `page` that an end of a connector is glued to a point of.
pub(crate) fn shapes_with_glued_points(doc: &Document, page: u32) -> HashSet<u32> {
    let Some(p) = doc.page(page) else { return HashSet::new() };
    p.connects.iter().filter(|c| c.to_part.and_then(index_of).is_some()).map(|c| c.to_sheet).collect()
}
