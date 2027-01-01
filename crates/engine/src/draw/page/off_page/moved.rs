//! What becomes of a pair when one of its shapes has another place or `ID` afterwards: it goes along. A shape dropped on the tab of another page is there with a new `ID`, and one that
//! is changed to another shape takes a new `ID` on its page.

use std::collections::{BTreeMap, HashMap};

use diacraft_doc::{Document, Shape};

use super::partners::Partners;
use super::twin::{self, may_be_paired, named_by};
use crate::draw::page_index;
use crate::draw::worked::Worked;

/// The two places of each pair, each a page and an `ID`.
type Places = BTreeMap<(u32, u32), (u32, u32)>;

/// Writes the new places into the rows of the pairs of the shapes that go from page `source` to page `target`. `ids` says which `ID` each shape has there; the originals still stand on `source`.
/// A pair by unique ids gets DiaCraft's rows, for the shape on the new page has not the id that the other names. Both shapes of a pair may go at once.
pub(crate) fn go_along(doc: &mut Document, source: u32, target: u32, ids: &HashMap<u32, u32>) {
    let places = new_places(doc, source, target, ids);
    write(doc, &places);
}

/// Writes the new `ID`s into the rows of the pairs of the shapes of page `page` that have taken them. `ids` says which `ID` each shape has now for the one it had.
pub(crate) fn renumber(doc: &mut Document, page: u32, ids: &HashMap<u32, u32>) {
    let places = renumbered_places(doc, page, ids);
    write(doc, &places);
}

/// Writes the rows of the pairs. Where a row cannot be written, that pair ends and the edit goes on.
fn write(doc: &mut Document, places: &Places) {
    for (one, other) in places {
        let was = doc.clone();
        if let Err(problem) = twin::write(doc, *one, *other) {
            log::warn!("two references are no pair any more: {}", problem.message);
            *doc = was;
        }
    }
}

/// The places of the pairs that the shapes of `ids` are in, once they have moved from page `source` to page `target`.
fn new_places(doc: &Document, source: u32, target: u32, ids: &HashMap<u32, u32>) -> Places {
    let worked = Worked::new(doc);
    let mut partners = Partners::new(&worked);
    let mut out = Places::new();
    for (id, moved) in ids {
        let Some(at) = page_index::find_shape(doc, source, *id) else { continue };
        if !doc.shape(&at).is_some_and(|shape| may_be_paired(shape)) {
            continue;
        }
        let Some(other) = partners.of_moved(source, &at) else { continue };
        let there = match ids.get(&other.id).filter(|_| other.page == source) {
            Some(moved) => (target, *moved),
            None => other.key(),
        };
        keep(&mut out, (target, *moved), there);
    }
    out
}

/// The places of the pairs that the shapes of page `page` with the new `ID`s of `ids` were in under their old ones. The unique id of a shape stays, so a pair by unique ids needs nothing.
fn renumbered_places(doc: &Document, page: u32, ids: &HashMap<u32, u32>) -> Places {
    let shape = |(page, id): (u32, u32)| -> Option<&Shape> { doc.shape(&page_index::find_shape(doc, page, id)?).map(AsRef::as_ref) };
    let mut out = Places::new();
    for (was, now) in ids {
        let Some(named) = shape((page, *now)).and_then(named_by).filter(|named| *named != (page, *was)) else { continue };
        let there = match ids.get(&named.1).filter(|_| named.0 == page) {
            Some(now) => (page, *now),
            None => named,
        };
        if shape(there).and_then(named_by) == Some((page, *was)) {
            keep(&mut out, (page, *now), there);
        }
    }
    out
}

/// Keeps the pair of `one` and `other`, once: a pair whose two shapes both have a new place is found from each of them.
fn keep(places: &mut Places, one: (u32, u32), other: (u32, u32)) {
    if !places.contains_key(&other) {
        places.insert(one, other);
    }
}
