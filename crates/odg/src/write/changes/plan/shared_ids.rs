//! **Shapes of a page that share an id, on a page whose order a save changes** (and the row of `draw:start-shape`).
//!
//! A reader takes a name for the first shape of the page that holds it. DiaCraft gives every shape an id of its own, but a file of another program may hold one twice: its connectors then mean the first
//! holder, and nothing names the other. A save that puts another holder before that one would leave every such connector to it, so the save gives **the other** an id of its own, which is free in the
//! whole file ([`settle`]), and what names the shared id means the shape it meant. The holder that is first keeps the id, and so does a holder that stays behind it, one that nothing names, and every shape
//! of a page whose elements stand as they stood. DiaCraft's own data names a shape by its number and is not touched.
//!
//! The connectors are not all that may name a shape. An animation of the page names it as they do. What an attribute of another program means, a link into the drawing or the metadata of the package, nothing says: a connector glued to
//! the shape then refuses the save in words, for either choice may break what the attribute means.
//!
//! The pages are looked at before anything of the part is written ([`find`]), one look at each shape's start tag; only when an id is held twice are the part and the other one scanned for what
//! names it and for the ids there are.

use std::collections::{HashMap, HashSet};

use super::FacePlan;
use crate::index::PageSource;
use crate::read::values::names::Ns;
use crate::write::changes::compare::{Joined, PageDiff, end_named};
use crate::write::elements::frame::Editor;
use crate::write::elements::shapes::WORDS_ID_HELD;
use crate::write::elements::shapes::holders::id_on;
use crate::write::markup::scan::{IdRef, Kind, Scan, ScanPage, scan_part_asking};
use crate::write::save::splice_part_phases::other_part::other_part;
use crate::write::splice::attrs::{TagEdit, as_read};
use crate::write::{Ask, PartSplice, WriteError};

/// What the pages of a part whose order a save changes hold of shared ids.
#[derive(Debug, Default)]
pub(in crate::write) struct SharedIds {
    /// The ids that shapes of a page share, by where the page's start tag is.
    pages: HashMap<usize, Vec<Shared>>,
    /// What names one of them beside the ends of connectors.
    refs: Vec<IdRef>,
    /// The largest number of an id of the file, in either part.
    largest: u64,
}

/// An id that shapes of a page share, and the ordinals of the shapes, in the order of the file.
#[derive(Debug)]
struct Shared {
    id: String,
    holders: Vec<u32>,
}

/// An end of a connector that the save left as it was, whose shape shares its id with another: the connector's ordinal after the save, which end, and the shape's ordinal and the part that the model has
/// it glued to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) struct KeptEnd {
    pub connector: u32,
    pub start: bool,
    pub to: (u32, u32),
}

/// What names the shared ids of a page in the file that the save makes.
struct Named {
    /// The ids, by their place among the shared ones, that an end of a connector which the save leaves as it was names.
    by_ends: HashSet<usize>,
    /// The shapes, by ordinal, that the save glues an end to.
    anew: HashSet<u32>,
    /// The ids that another attribute names of which the standard says that it names a shape of the page, and those that one names of which nothing says so, anywhere in the part.
    known: HashSet<String>,
    unknown: HashSet<String>,
}

impl Named {
    fn of(ed: &mut Editor<'_, '_>, scan: &ScanPage, diff: &PageDiff, ends: &HashMap<(u32, bool), usize>) -> Result<Named, WriteError> {
        let refs = &ed.shared_ids.refs;
        ed.work
            .charge_steps(diff.survivors.len().saturating_add(diff.new_connects.len()).saturating_add(diff.glue.len()).saturating_add(refs.len()))?;
        let targets: HashSet<u32> = diff.new_connects.iter().map(|c| c.to_sheet).collect();
        let by_new = diff.survivors.iter().filter(|(id, _)| targets.contains(id)).map(|(_, ord)| *ord);
        let by_edit = diff.glue.iter().filter_map(|edit| if let Joined::Ord(ord) = edit.to?.at { Some(ord) } else { None });
        let ids = |known: bool| {
            refs.iter().filter(move |of| of.known == known && (!known || (scan.open.0..scan.end).contains(&of.at))).map(|of| of.id.clone())
        };
        Ok(Named {
            by_ends: ends.values().copied().collect(),
            anew: by_new.chain(by_edit).collect(),
            known: ids(true).collect(),
            unknown: ids(false).collect(),
        })
    }
}

/// Looks for the ids that shapes share on the pages of the part `bytes` whose order the save changes.
pub(in crate::write) fn find(args: &mut PartSplice<'_, '_, '_, '_>, bytes: &[u8], scan: &mut Scan) -> Result<SharedIds, WriteError> {
    let mut found = SharedIds::default();
    for diff in args.pages.iter().filter(|diff| !diff.levels.is_empty() || diff.regroup.is_some()) {
        let (PageSource::Page(at) | PageSource::MasterPage(at)) = diff.source;
        let Some(page) = scan.pages.get(at) else { continue };
        let mut holders: HashMap<String, Vec<u32>> = HashMap::new();
        holders.try_reserve(page.shapes.len()).map_err(|_| starved(page.shapes.len()))?;
        for (shape, ord) in page.shapes.iter().zip(1u32..) {
            // (A name that is empty names no shape.)
            if let Some(id) = id_on(bytes, shape, &mut scan.scopes, args.work)?.filter(|id| !id.is_empty()) {
                holders.entry(id).or_default().push(ord);
            }
        }
        let mut shared: Vec<Shared> = holders.into_iter().filter(|(_, of)| of.len() > 1).map(|(id, holders)| Shared { id, holders }).collect();
        if !shared.is_empty() {
            shared.sort_unstable_by_key(|shared| shared.holders.first().copied());
            found.pages.insert(page.open.0, shared);
        }
    }
    if found.pages.is_empty() {
        return Ok(found);
    }
    let refs_to: HashSet<String> = found.pages.values().flatten().map(|shared| shared.id.clone()).collect();
    let ask = Ask { refs_to, holder: true, ..Ask::default() };
    let again = scan_part_asking(bytes, args.kind, &ask, args.limits, args.work)?;
    let other = other_part(args.source, args.kind, args.limits, args.work)?;
    found.refs = again.id_refs;
    found.refs.extend(in_the_metadata(args, &ask.refs_to)?);
    found.largest = again.max_id.max(other.map_or(0, |scan| scan.max_id));
    Ok(found)
}

/// The ids among `ids` that the metadata of the package (`manifest.rdf`, ODF 1.4 Part 2) says something of: the address of an element of a part ends in `#` and its id. Nothing says which holder is meant.
fn in_the_metadata(args: &mut PartSplice<'_, '_, '_, '_>, ids: &HashSet<String>) -> Result<Vec<IdRef>, WriteError> {
    if args.source.is_flat() {
        return Ok(Vec::new());
    }
    let Some(rdf) = args.source.part("manifest.rdf", args.work)? else { return Ok(Vec::new()) };
    let addresses =
        rdf.split(|b| matches!(b, b'"' | b'\'')).filter_map(|value| value.rsplit(|b| *b == b'#').next().filter(|id| id.len() < value.len()));
    Ok(addresses.map(as_read).filter(|id| ids.contains(id)).map(|id| IdRef { at: 0, id, known: false }).collect())
}

/// Gives an id of its own to each shape of the page that shares one and would stand before the shape that something names by it. `new_ord` is the ordinal of each element after the save. Gives the ends of the
/// connectors that the save left as they were, glued to a shape that shares its id: the check of the glue reads them back.
pub(super) fn settle(
    ed: &mut Editor<'_, '_>,
    scan: &ScanPage,
    diff: &PageDiff,
    faces: &[FacePlan<'_>],
    new_ord: &[u32],
) -> Result<Vec<KeptEnd>, WriteError> {
    let Some(shared) = ed.shared_ids.pages.remove(&scan.open.0) else { return Ok(Vec::new()) };
    let now = |ord: u32| new_ord.get(ord as usize).copied().filter(|n| *n != 0);
    let ends = named_ends(ed, scan, diff, &shared, &now)?;
    let named = Named::of(ed, scan, diff, &ends)?;
    // A group's own figure that is written again holds no id.
    let again: HashSet<u32> = faces.iter().filter_map(|plan| if let FacePlan::Again(face, _) = plan { Some(*face) } else { None }).collect();
    // The ids that the save gives beside these are past the largest of the part, one for each new connection and each end glued at most.
    let given = diff.new_connects.len().saturating_add(diff.glue.len()) as u64;
    let largest = ed.max_id.saturating_add(given).max(ed.shared_ids.largest).max(ed.work.largest_id);
    let mut next = largest;
    for (at, of) in shared.iter().enumerate() {
        ed.work.charge_steps(of.holders.len())?;
        let mut stand = of.holders.iter().filter(|ord| !again.contains(ord)).filter_map(|ord| Some((*ord, now(*ord)?)));
        let Some((first, place)) = stand.next() else { continue };
        let before: Vec<u32> = stand.filter(|(_, at)| *at < place).map(|(ord, _)| ord).collect();
        // What the file named by the id was its first holder: once that is taken away, nothing names the next one but what this save glues to it.
        let stays = of.holders.first() == Some(&first);
        let glued = named.anew.contains(&first) || (stays && named.by_ends.contains(&at));
        if before.is_empty() || !(glued || (stays && named.known.contains(of.id.as_str()))) {
            continue;
        }
        if named.unknown.contains(of.id.as_str()) {
            if glued {
                return Err(WriteError::Unsupported(WORDS_ID_HELD));
            }
            continue;
        }
        for ord in before {
            next = next.saturating_add(1);
            if !crate::fault::leaves_shared_ids() {
                give(ed, scan, ord, &of.id, &format!("id{next}"))?;
            }
        }
    }
    if next != largest {
        ed.max_id = next;
    }
    as_the_model_has_them(ed, diff, &ends, &now)
}

/// The ends of the connectors of the page, by the connector's ordinal and the end, that stay and that the save writes nothing of, whose element names a shared id: its place among `shared`.
fn named_ends(
    ed: &mut Editor<'_, '_>,
    scan: &ScanPage,
    diff: &PageDiff,
    shared: &[Shared],
    now: &dyn Fn(u32) -> Option<u32>,
) -> Result<HashMap<(u32, bool), usize>, WriteError> {
    let places: HashMap<&str, usize> = shared.iter().enumerate().map(|(at, of)| (of.id.as_str(), at)).collect();
    let edited: HashSet<(u32, bool)> = diff.glue.iter().map(|edit| (edit.ord, edit.start)).collect();
    let mut ends = HashMap::new();
    for (shape, ord) in scan.shapes.iter().zip(1u32..).filter(|(shape, _)| shape.kind == Kind::Connector) {
        if now(ord).is_none() {
            continue;
        }
        let tag = TagEdit::new(ed.bytes, shape.open, shape.scope, ed.work)?;
        for (start, name) in [(true, "start-shape"), (false, "end-shape")] {
            if !edited.contains(&(ord, start))
                && let Some(at) = tag.find(&mut ed.scopes, Ns::Draw, name, ed.work)
                && let Some(place) = places.get(tag.read_text(at).as_str())
            {
                ends.try_reserve(1).map_err(|_| starved(ends.len()))?;
                ends.insert((ord, start), *place);
            }
        }
    }
    Ok(ends)
}

/// Writes `own` for the shared id `id` on the element `ord`, in each of its two attributes that holds it.
fn give(ed: &mut Editor<'_, '_>, scan: &ScanPage, ord: u32, id: &str, own: &str) -> Result<(), WriteError> {
    let shape = super::element(scan, ord)?;
    let tag = TagEdit::new(ed.bytes, shape.open, shape.scope, ed.work)?;
    for ns in [Ns::Xml, Ns::Draw] {
        if let Some(at) = tag.find(&mut ed.scopes, ns, "id", ed.work).filter(|at| tag.read_text(*at) == id) {
            ed.work.charge_attribute(ed.limits)?;
            if ns == Ns::Xml { tag.set_xml_id(&mut ed.splicer, at, own)? } else { tag.set(&mut ed.splicer, at, own)? }
        }
    }
    Ok(())
}

/// The ends `ends` with what the model has each glued to, in the model's order. An end that the model has no connection of is none of them.
fn as_the_model_has_them(
    ed: &mut Editor<'_, '_>,
    diff: &PageDiff,
    ends: &HashMap<(u32, bool), usize>,
    now: &dyn Fn(u32) -> Option<u32>,
) -> Result<Vec<KeptEnd>, WriteError> {
    let Some(page) = ed.doc.pages.get(diff.page_at).filter(|_| !ends.is_empty()) else { return Ok(Vec::new()) };
    ed.work.charge_steps(diff.survivors.len().saturating_add(page.connects.len()))?;
    let ords: HashMap<u32, u32> = diff.survivors.iter().copied().collect();
    let mut told: HashSet<(u32, bool)> = HashSet::new();
    let mut kept = Vec::new();
    kept.try_reserve(ends.len()).map_err(|_| starved(ends.len()))?;
    for row in page.connects.iter() {
        let end = ords.get(&row.from_sheet).copied().zip(end_named(row.from_cell.as_deref()));
        let to = ords.get(&row.to_sheet).and_then(|ord| now(*ord)).zip(row.to_part);
        let (Some((ord, start)), Some(to)) = (end, to) else { continue };
        if ends.contains_key(&(ord, start))
            && let Some(connector) = now(ord)
            && told.insert((ord, start))
        {
            kept.push(KeptEnd { connector, start, to });
        }
    }
    Ok(kept)
}

/// The refusal for want of memory for `items` ids.
fn starved(items: usize) -> WriteError {
    WriteError::Limit { what: "memory for the ids of a page's shapes", max: items as u64 }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/plan/shared_ids/tests.rs"]
mod tests;
