//! The lines of a page of the file that a save makes connectors of, and what is glued to them.

use std::collections::HashSet;

use diacraft_doc::{Page, Shape};

use super::super::document::in_file::InFile;
use super::super::group_element::{is_held_as_connector, is_held_as_line};
use super::super::{GlueEdit, GlueTo, Joined, Nodes, PageDiff, end_named};
use crate::ext::tier3::Natives;
use crate::index::PageShapes;
use crate::write::{WriteError, WriteWork};

/// **An end of a connector of the file that is glued to a line which the save makes a connector is glued anew**, though it is glued where it was: LibreOffice holds no glue to a connector, so the end is
/// written free, and its glue is carried in DiaCraft's data. `held` is the index of the page that the caller holds, `file` what the read of the file says of its shapes.
///
/// A page with no such line costs one look for each end glued anew, whose making was charged. A page with one costs a pass over its shapes and its connections.
pub(in crate::write::changes::compare) fn glue_what_is_on_them(
    page: &mut PageDiff,
    doc: &Page,
    (nodes, held, file): (&Nodes<'_>, &PageShapes, &InFile<'_>),
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let glued = page.glue.iter().filter(|end| end.to.is_some()).map(|end| end.ord);
    let made: HashSet<u32> = glued.filter(|ord| is_held(nodes, file, *ord, is_held_as_line)).collect();
    if made.is_empty() {
        return Ok(());
    }
    work.charge_steps(nodes.doc.len().saturating_add(doc.connects.len()).saturating_add(page.glue.len()))?;
    let stays: HashSet<u32> = nodes.doc.iter().map(|node| node.ord).collect();
    // The ends that are glued to one of them, but those that the model glued otherwise than the file: these are edits already.
    let anew: HashSet<(u32, bool)> = page.glue.iter().map(|end| (end.ord, end.start)).collect();
    let mut on_them: Vec<GlueEdit> = Vec::new();
    for connect in &doc.connects {
        let Some(start) = end_named(connect.from_cell.as_deref()) else { continue };
        let (Some(ord), Some(target), Some(part)) = (held.ordinal(connect.from_sheet), held.ordinal(connect.to_sheet), connect.to_part) else {
            continue;
        };
        if !made.contains(&target) || anew.contains(&(ord, start)) || !stays.contains(&ord) || !is_held(nodes, file, ord, is_held_as_connector) {
            continue;
        }
        on_them.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the connections of a page", max: on_them.len() as u64 })?;
        on_them.push(GlueEdit { ord, start, to: Some(GlueTo { target: connect.to_sheet, part, at: Joined::Ord(target) }), by_formula: None });
    }
    if !on_them.is_empty() {
        on_them.append(&mut page.glue);
        page.glue = super::begin_before_end(on_them);
    }
    Ok(())
}

/// Whether the file has the element `ord` as `kind` says.
fn is_held(nodes: &Nodes<'_>, file: &InFile<'_>, ord: u32, kind: fn(&Shape, Option<&Natives>) -> bool) -> bool {
    let base = nodes.by_ord.get(&ord).and_then(|at| nodes.base.get(*at));
    base.is_some_and(|node| kind(node.shape, file.natives(node.id).as_ref()))
}
