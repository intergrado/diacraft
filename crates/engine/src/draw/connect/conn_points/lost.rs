//! What the connectors of a shape do when a connection point goes by something other than a halving: a master that lost a point takes it from its instances too. The
//! ends glued to a point that went are glued to the whole shape, as a halving glues the ends of the points it takes off a shape that keeps none.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::edit::{EndChoice, glue_to_whole, which_of};
use crate::draw::conn_refs::index_of;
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

/// The shape and what names its point, from a renumbering's refusal to leave a name with no point, whose words are a halving's.
pub(crate) fn named_point(message: &str) -> Option<(&str, &str)> {
    let said = message.strip_prefix("halving would remove the last connection point of shape ")?;
    said.strip_suffix(" names")?.split_once(", which ")
}

/// A refusal of the renumbering in the words of an update: the code is a halving's too, and says so.
pub(crate) fn reworded(problem: Problem) -> Problem {
    match named_point(&problem.message) {
        Some((shape, named_by)) => {
            Problem::failed(format!("the update would remove the last connection point of shape {shape}, which {named_by} names"))
        }
        None => problem,
    }
}

/// Puts every end of a connector on `page` that is glued to a row of `shape` in `lost` on the whole shape. → how many ends went there.
pub(super) fn glue_lost_rows(doc: &mut Document, page: u32, shape: u32, lost: &HashSet<u32>) -> Result<usize, Problem> {
    if lost.is_empty() {
        return Ok(0);
    }
    let choices = ends_on(doc, page, shape, lost);
    glue_to_whole(doc, page, shape, &choices)?;
    Ok(choices.len())
}

/// Puts every end of a connector on `page` that is glued to a point of `shape` on the whole shape: the shape that had the points is another now. → the ends put there.
pub(crate) fn glue_points_to_whole(doc: &mut Document, page: u32, shape: u32) -> Result<usize, Problem> {
    let rows: HashSet<u32> = doc
        .page(page)
        .map_or_else(HashSet::new, |p| p.connects.iter().filter(|c| c.to_sheet == shape).filter_map(|c| c.to_part.and_then(index_of)).collect());
    let choices = ends_on(doc, page, shape, &rows);
    glue_to_whole(doc, page, shape, &choices)?;
    Ok(choices.len())
}
