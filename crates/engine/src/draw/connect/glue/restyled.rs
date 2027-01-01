//! The connectors that take another routing style, or are reset: they are laid anew, and an end glued to the whole of a shape goes to the side the style takes.

use std::collections::{BTreeMap, HashSet};

use diacraft_doc::Document;

use super::{WHOLE_SHAPE, from_odg, place_new_ends};
use crate::draw::connectors::Which;
use crate::draw::read::Reader;
use crate::draw::settle::settle_forced;
use crate::draw::{Problem, scan};

/// What the begin and the end of a connector are glued to: the shape, and the part of it.
type Ends = [Option<(u32, Option<u32>)>; 2];

/// **Lays connectors `ids` of page `page` anew, as lines made this moment are laid**: their ends on whole shapes choose their sides, and each is routed whatever else holds. Every way to give a line
/// another style ends here, a style of its own as one of its page, by a command and by a cell, and so does a reset: where a line runs says nothing of how it came to its style. `before` is
/// the drawing as the edit found it.
pub(crate) fn lay_anew(doc: &mut Document, before: &Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    place_restyled(doc, page, ids)?;
    settle_forced(doc, before, page, &[], ids, ids)
}

/// Places anew the ends of connectors `ids` of page `page` that are glued to the whole of a shape, as the next change to the shape would. An end on a point or free stays where it is, and so do both
/// ends of a connector glued twice to one shape and of one of an `.odg` drawing. The caller settles after, which works out what reads the ends.
fn place_restyled(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let Some(p) = doc.page(page) else { return Ok(()) };
    let asked: HashSet<u32> = ids.iter().copied().collect();
    // The shape each end is glued to and how, by its first row.
    let mut glue: BTreeMap<u32, Ends> = BTreeMap::new();
    for row in p.connects.iter().filter(|row| asked.contains(&row.from_sheet)) {
        let end = match row.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => 0,
            Some("EndX" | "EndY") => 1,
            _ => continue,
        };
        glue.entry(row.from_sheet).or_default()[end].get_or_insert((row.to_sheet, row.to_part));
    }
    let shape = |end: &Option<(u32, Option<u32>)>| end.map(|(shape, _)| shape);
    glue.retain(|_, ends| ends.iter().flatten().any(|(_, part)| *part == Some(WHOLE_SHAPE)) && shape(&ends[0]) != shape(&ends[1]));
    if glue.is_empty() {
        return Ok(());
    }
    let found = scan::find_named(doc, page, &glue.keys().copied().collect())?;
    let reader = Reader::new(doc);
    let placed: Vec<u32> = glue.into_keys().filter(|id| found.get(id).is_some_and(|at| !from_odg(&reader, at))).collect();
    if !placed.is_empty() {
        place_new_ends(doc, page, &placed, &[Which::Begin, Which::End])?;
    }
    Ok(())
}
