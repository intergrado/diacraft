//! What a drawing holds that no shape shows and that a save keeps: a document, a control, a picture or a linked address that a relationship of a page or master leads to, and that no shape names.
//! DiaCraft up to 0.3.0 left them behind at a delete, and another program may leave them so. A save cannot tell the two apart, so a person is told, and takes
//! them out. The page or master itself may be gone: its rows are then all that is left of it.

mod gone;

use std::collections::{HashMap, HashSet};

use diacraft_doc::package::{Care, LeadNames, TakenOut, is_lead};
use diacraft_doc::{Document, Format, Part, Rel, VsdxHeld};
use diacraft_opc::name::{fold, resolve};
use std::sync::Arc;

use super::{let_go, macro_names, parts_let_go, removed};
use gone::Gone;

/// What no shape shows, and what taking it out takes.
#[derive(Debug, Default)]
pub struct Unshown {
    /// Each thing once, in the order of the relationships.
    pub items: Vec<UnshownRow>,
    /// The relationships that lead to them.
    rows: Vec<Rel>,
    /// The folded names of the parts that go with these relationships.
    parts: HashSet<String>,
}

/// What a thing that no shape shows is, by the relationship that leads to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnshownKind {
    /// An embedded document.
    Document,
    /// An ActiveX control's data.
    Control,
    /// A picture.
    Picture,
    /// An address outside the package.
    Link,
}

/// One thing that no shape shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnshownRow {
    pub kind: UnshownKind,
    /// The name of its part, or the address outside the package.
    pub name: String,
    /// The bytes of its part, and 0 for an address.
    pub bytes: u64,
}

impl Unshown {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// What no shape of `doc` shows and a save would keep: what a save lets go of by itself is not counted. Nothing of a macro project, and nothing in doubt.
pub fn unshown(doc: &Document) -> Unshown {
    if doc.vsdx.as_deref().is_none_or(|held| !held.rels.iter().any(|row| is_lead(&row.kind))) {
        return Unshown::default();
    }
    let kept = let_go(doc);
    let doc = kept.as_ref().unwrap_or(doc);
    let Some(held) = doc.vsdx.as_deref() else { return Unshown::default() };
    let rows = rows_no_shape_names(doc, held);
    if rows.is_empty() {
        return Unshown::default();
    }
    let places: HashSet<usize> = rows.iter().copied().collect();
    let parts = parts_let_go(doc, held, &places);
    let mut out = Unshown { parts, ..Unshown::default() };
    let mut seen: HashSet<String> = HashSet::new();
    let held_parts = doc.parts.iter().filter(|part| part.format == Format::Vsdx);
    let by_name: HashMap<String, &Arc<Part>> = held_parts.map(|part| (fold(&part.name), part)).collect();
    for row in rows.iter().filter_map(|at| held.rels.get(*at)) {
        let (name, bytes) = if row.external {
            (row.target.to_string(), 0)
        } else {
            let Some(target) = resolve(&row.source, &row.target).map(|name| fold(&name)).filter(|name| out.parts.contains(name)) else { continue };
            let Some(part) = by_name.get(&target) else { continue };
            (part.name.to_string(), part.bytes.len() as u64)
        };
        out.rows.push(row.clone());
        if seen.insert(fold(&name)) {
            out.items.push(UnshownRow { kind: kind_of(row), name, bytes });
        }
    }
    out
}

/// `doc` without what `unshown` names, and the record of what went: its relationships, the parts that only those led to, and their content types.
pub fn without_unshown(doc: &Document, unshown: &Unshown) -> (Document, TakenOut) {
    let Some(held) = doc.vsdx.as_deref().filter(|_| !unshown.is_empty()) else { return (doc.clone(), TakenOut::default()) };
    let key = |row: &Rel| (row.source.clone(), row.id.clone(), row.target.clone(), row.external);
    let going: HashSet<_> = unshown.rows.iter().map(key).collect();
    let rows: HashSet<usize> = held.rels.iter().enumerate().filter(|(_, row)| going.contains(&key(row))).map(|(at, _)| at).collect();
    let taken = TakenOut { rels: unshown.rows.clone(), ..TakenOut::default() };
    (removed(doc, held, &rows, &unshown.parts), taken)
}

/// The places of the relationships of pages and masters, there or gone, of the four kinds, that no shape names and that do not lead to a macro project or to a picture a shape shows.
fn rows_no_shape_names(doc: &Document, held: &VsdxHeld) -> Vec<usize> {
    let pages = doc.pages.iter().filter_map(|page| page.part_name.as_deref());
    let masters = doc.masters.iter().filter_map(|master| master.part_name.as_deref());
    let sheets: HashSet<String> = pages.chain(masters).map(fold).collect();
    let gone = Gone::of(doc, held);
    let (macros, shown) = (macro_names(doc), pictures_shown(doc));
    let of_a_sheet = |row: &Rel| {
        let source = fold(&row.source);
        sheets.contains(&source) || gone.was_a_sheet(&source)
    };
    let may_be_unshown = |row: &Rel| {
        is_lead(&row.kind)
            && of_a_sheet(row)
            && (row.external
                || resolve(&row.source, &row.target).is_some_and(|name| {
                    let name = fold(&name);
                    !macros.contains(&name) && !shown.contains(&name)
                }))
    };
    let leads: Vec<(usize, &Rel)> = held.rels.iter().enumerate().filter(|(_, row)| may_be_unshown(row)).collect();
    if leads.is_empty() {
        return Vec::new();
    }
    let ids = leads.iter().map(|(_, row)| row.id.to_string()).collect();
    // A drawing past the limits of the walk is not judged.
    let Some(names) = LeadNames::of(doc, &ids, Care::MayBe) else { return Vec::new() };
    leads.into_iter().filter(|(_, row)| !names.has(&row.source, &row.id)).map(|(at, _)| at).collect()
}

/// The folded names of the parts of the pictures that shapes show.
fn pictures_shown(doc: &Document) -> HashSet<String> {
    let lists = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes));
    lists.flat_map(|shapes| shapes.walk()).filter_map(|(shape, _)| shape.foreign.as_ref()?.picture.as_ref()).map(|media| fold(&media.part)).collect()
}

fn kind_of(row: &Rel) -> UnshownKind {
    if row.external {
        UnshownKind::Link
    } else if row.kind.ends_with("/activeXControlBinary") {
        UnshownKind::Control
    } else if row.kind.ends_with("/image") {
        UnshownKind::Picture
    } else {
        UnshownKind::Document
    }
}
