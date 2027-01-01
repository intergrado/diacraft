//! The index a save gives: where each shape of the drawing is in the bytes it made, which the next save compares the drawing with.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Page, Shape};

use crate::index::{Fingerprint, HeldPage, NEW_MASTER, PageShapes, PageSource, ReadCost, ShapeIndex};
use crate::members::from_master::FromMaster;
use crate::members::given::{Given, GivenName};
use crate::write::changes::compare::Diff;
use crate::write::elements::groups::GroupGlue;
use crate::write::markup::scan::PartKind;
use crate::write::{GroupGlues, PartOut};

/// The index of the save: each page the splice changed has its new index, every other the one the caller held; the cost is that of the read of
/// the file just before the edits, which the file saved costs nearly the same as.
///
/// **The writer owns repeat saves.** The next save compares the model with the file read again, and a file read again is not the model
/// saved (a new shape comes back with the sections, formulas and attributes a read gives every shape; a shape a connector names comes back with an
/// id the model has not; a page that moved to a copy of its master page comes back naming it). So each page this save made or changed carries the
/// model's page as the model had it, which is what the next save compares the model with for that page; the file read again still says how many
/// elements there are, and the package's fingerprint says the index goes with the bytes. A page this save did not change keeps what it had.
///
/// **Every page carries what the save names the points of its groups by** (`group_glue`), whether or not the save changed the page: the document file says them, and the next save compares them
/// with the ones it writes to know whether the connectors glued to a group are to be named again. **And the names of the groups the file holds under another name** (`given`), likewise.
pub(in crate::write) fn new_index(
    held: &ShapeIndex,
    outs: &[(PartKind, PartOut)],
    cost: ReadCost,
    (doc, diff): (&Document, &Diff),
    (fingerprint, group_glue, given, from_master): (Fingerprint, &GroupGlues, &Given, &FromMaster),
) -> ShapeIndex {
    let mut given_of: HashMap<u32, HashMap<u32, GivenName>> = HashMap::new();
    for ((page, group), names) in given {
        given_of.entry(*page).or_default().insert(*group, names.clone());
    }
    let mut glue_of: HashMap<u32, HashMap<u32, GroupGlue>> = HashMap::new();
    for ((page, group), glue) in group_glue.iter() {
        glue_of.entry(*page).or_default().insert(*group, *glue);
    }
    let mut changed: HashMap<usize, &PageShapes> = HashMap::new();
    for (_, out) in outs {
        for (at, shapes) in &out.applied {
            changed.insert(*at, shapes);
        }
    }
    // A master page copied is put after the master page it is the copy of, and the master pages after it are one further on. The places are sorted
    // once and each page is one binary search in them (a count of them for each page would be quadratic in the pages and the splits).
    let mut inserted: Vec<usize> = outs.iter().flat_map(|(_, out)| out.masters_inserted.iter().copied()).collect();
    inserted.sort_unstable();
    let mut removed: Vec<usize> = outs.iter().flat_map(|(_, out)| out.masters_removed.iter().copied()).collect();
    removed.sort_unstable();
    let mut places: HashMap<&str, usize> = HashMap::new();
    for (place, name) in diff.pages_plan.order.iter().enumerate() {
        places.entry(name.as_str()).or_insert(place);
    }
    // The shapes of a page that this save left alone may be read otherwise now, by a style or a layer it changed: the next save has the file say what it says of them.
    let beside_changed = diff.beside_the_shapes();
    // A page of the file that stays is put at the place its element has after the save, and each carries the `ID` of the page of the model it is.
    let mut foreground = 0usize;
    let pages = doc
        .pages
        .iter()
        .enumerate()
        .filter_map(|(at, model)| {
            let entry = diff.structure.matched.get(at).copied().flatten();
            let page = match (changed.get(&at), entry) {
                // A page this save changed (every page it applied is one that has a change) or added is read back as more than the model had of it (what its new shapes were
                // written with, the markup of its element): the next save compares the model with the model as it was saved.
                (Some(shapes), _) => {
                    (*shapes).clone().with_saved(Arc::clone(model)).with_left_to_master(crate::members::from_master::of_page(model, from_master))
                }
                // A page that names another master page now is the model as saved too: the file read again says the page's own markup, which names it.
                (None, Some(h)) if diff.pages_plan.back.repointed.contains(&at) => held.page(h).cloned()?.with_saved(Arc::clone(model)),
                // What the document file holds of the groups and the connections of a page is on no element of it: the page is the model as saved all the same once that was written.
                (None, Some(h)) if diff.docfile.is_some() && held.page(h).is_some_and(|page| differs_from_the_read(page, model)) => {
                    held.page(h).cloned()?.with_saved(Arc::clone(model)).with_left_to_master(crate::members::from_master::of_page(model, from_master))
                }
                (None, Some(h)) => {
                    let mut page = held.page(h).cloned()?;
                    page.read_mut().beside_changed |= beside_changed;
                    page
                }
                (None, None) => return None,
            };
            let mut page = shifted(page, &inserted, &removed)
                .with_page_id(model.id)
                .with_group_glue(glue_of.remove(&model.id).unwrap_or_default())
                .with_given(given_of.remove(&model.id).unwrap_or_default());
            if !model.background {
                page.source = PageSource::Page(foreground);
                foreground += 1;
            } else if let Some((name, _)) = diff.pages_plan.back.entries.backgrounds.get(&at)
                && let Some(&place) = places.get(name.as_str())
            {
                // The master pages are not where the file had them once some are added or taken out: each background page's is found by its name.
                page.source = PageSource::MasterPage(place);
            }
            Some(page)
        })
        .collect();
    ShapeIndex::from_pages(pages, cost).with_fingerprint(fingerprint)
}

/// Whether `model` has other shapes or connections than the page that `held` holds as it was read: the shapes at its top level are those of the read, shared, until something changes one.
fn differs_from_the_read(held: &PageShapes, model: &Page) -> bool {
    let Some(HeldPage::AsRead(read)) = held.held_page() else { return false };
    let shares = |(one, other): (&Arc<Shape>, &Arc<Shape>)| Arc::ptr_eq(one, other);
    model.shapes.len() != read.shapes.len() || !model.shapes.iter().zip(read.shapes.iter()).all(shares) || model.connects != read.connects
}

/// The page with its master page's place moved on by the master pages copied before it and back by those taken out before it: `inserted` are the
/// places a copy was put after and `removed` the places of those taken out, each sorted. A background page that the file lacks had no place, and is found by its name.
pub(in crate::write) fn shifted(mut page: PageShapes, inserted: &[usize], removed: &[usize]) -> PageShapes {
    if let PageSource::MasterPage(k) = page.source
        && page.source != NEW_MASTER
    {
        let (more, fewer) = (inserted.partition_point(|m| *m < k), removed.partition_point(|m| *m < k));
        page.source = PageSource::MasterPage((k + more).saturating_sub(fewer));
    }
    page
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/new_index/tests.rs"]
mod tests;
