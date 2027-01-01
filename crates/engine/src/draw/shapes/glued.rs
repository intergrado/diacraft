//! The connectors that a delete or a cut takes with the shapes they are glued to.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Cell, CellAddr, Document, SheetRef};

use super::{end_cells, named_by, subtree_ids};
use crate::draw::connect::connector_split::goes_as_connector;
use crate::draw::read::Reader;
use crate::draw::{Problem, layers, scan};

/// The most connectors a delete takes along with the shapes it names: a bound of its own, lower than the shapes a command may name, so that what a call takes out stays
/// bounded however much is glued to the shapes named. A shape with more connectors glued to it is refused in words (the connectors can be deleted first, or left with `connectors: false`).
pub(super) const MAX_CONNECTORS_ALONG: usize = 4_096;

/// Whether a `GUARD` holds the cell `name` of the line at `sheet`: an end held so is not made free by a delete.
pub(crate) fn is_held(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader.resolver().resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some_and(Cell::is_guarded))
}

/// The connectors a delete of the shapes `ids` takes along: every connector or pipeline ([`goes_as_connector`]) outside `ids` (and outside what `ids` hold) that a `Connect`
/// row glues, by its begin or its end, to one of the shapes `ids` or to a shape inside one, in ascending `ID` order, **but not one that the pointer cannot pick** (on a locked layer, or on
/// hidden ones only: the window leaves such a connector with a free end, and so does a delete). A row names a shape by its `ID` and finds the first shape of that `ID` in
/// document order, so a row that names an `ID` which a shape that stays has first is no row of a shape that goes (as `delete_shapes` reads it). A row that names a connector the page does not
/// hold is passed over, and a connector named twice is one. A guide among `ids` takes none along: a line it holds stays. At most [`MAX_CONNECTORS_ALONG`]; more is refused in words, with nothing
/// changed.
///
/// **What it costs.** A page with no `Connect` row, or none that glues a shape that stays, costs one pass over its rows and no walk of the page; else a few walks of it, however many shapes and
/// connectors there are: one finds the shapes `ids` name, one what is inside them, one the connectors, and the layers of the page, when it has any that is not plain, one more.
pub(crate) fn glued_connectors(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let Some(rows) = doc.page(page).map(|p| &p.connects) else { return Ok(Vec::new()) };
    let named: HashSet<u32> = crate::snap::hold::no_guides(doc, page, ids);
    let is_end = diacraft_doc::Connect::is_an_end;
    if !rows.iter().any(|c| !named.contains(&c.from_sheet) && is_end(c)) {
        return Ok(Vec::new());
    }
    // What goes: the shapes named and everything inside them, by the `ID`s that a `Connect` row finds in them.
    let found = scan::Named::of(doc, page, named.iter().copied())?;
    let (mut paths, mut inside): (Vec<Vec<u32>>, BTreeSet<u32>) = (Vec::new(), BTreeSet::new());
    for id in &named {
        if let Some((at, shape)) = found.get(*id).and_then(|at| doc.shape(at).map(|shape| (at, shape))) {
            inside.extend(subtree_ids(shape));
            paths.push(at.path.clone());
        }
    }
    let gone = named_by(doc, page, &paths, &inside)?;
    let wanted: BTreeSet<u32> =
        rows.iter().filter(|c| is_end(c) && gone.contains(&c.to_sheet) && !gone.contains(&c.from_sheet)).map(|c| c.from_sheet).collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let there = scan::find_named(doc, page, &wanted.iter().copied().collect())?;
    let standing = layers::page_standing(doc, page)?;
    let reader = Reader::new(doc);
    let sheet = |id: u32| there.get(&id).map(|at| SheetRef::Shape(at.clone()));
    // A dimension line, a drawn line and every other line that is no connector stays, with that end free.
    let connectors: HashSet<u32> = wanted.iter().copied().filter(|&id| sheet(id).is_some_and(|line| goes_as_connector(&reader, &line))).collect();
    // But such a line whose end there a `GUARD` holds cannot be let go, and goes: a Delete is never refused for a line that would stay.
    let held: HashSet<u32> = rows
        .iter()
        .filter(|c| gone.contains(&c.to_sheet) && wanted.contains(&c.from_sheet) && !connectors.contains(&c.from_sheet))
        .filter_map(|c| {
            let (line, (x, y)) = (sheet(c.from_sheet)?, end_cells(c.from_cell.as_deref())?);
            [x, y].iter().any(|name| is_held(&reader, &line, name)).then_some(c.from_sheet)
        })
        .collect();
    let goes = |id: &u32| (connectors.contains(id) || held.contains(id)) && !standing.get(id).is_some_and(|st| st.locked || st.hidden);
    let along: Vec<u32> = wanted.iter().copied().filter(goes).collect();
    if along.len() > MAX_CONNECTORS_ALONG {
        return Err(Problem::bad(format!(
            "{} connectors are glued to the shapes, and a delete takes at most {MAX_CONNECTORS_ALONG} along: delete some of them first, or give connectors: false to leave them with a free end",
            along.len()
        )));
    }
    Ok(along)
}
