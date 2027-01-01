//! What the shapes of a copy need of the drawing's package: the relationships that they name, and the held parts that these lead to.
//!
//! A shape that shows an embedded object holds the `Id` of a relationship of its page, and not the object. The clipboard holds both, and [`HeldObjects::give`] is the one way they come to a page:
//!
//! - **On the shape's own page** what the drawing holds still is left as it is, and what it has let go since comes back (the shape was cut and the drawing became what its new file reads as).
//! - **On another page** that has a part, the shape names a row of that part: the one that a shape there names for the same document or address, else a new one. A page with no part is a copy of a
//!   page to the writers, so its shape says which part its `Id` belongs to, as a shape of a duplicated page does. The document stays one part, however many shapes show it.
//!
//! **In another drawing** the objects come with the shapes in the shapes format (`crossing.rs`), and that drawing takes them as its own (`arriving.rs`). A drawing that came from no package gets the
//! relationships of these objects and nothing else of one.

mod arriving;
mod crossing;
mod given;
mod taken_ids;

pub use arriving::BROUGHT_WHOLE_DOCUMENTS;
pub(super) use crossing::Crossing;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{Care, around_shapes, each_named_id, is_lead};
use diacraft_doc::{
    Document, ForeignData, Format, MAX_PARTS, MAX_SHAPE_DEPTH, Part, Passthrough, Placed, RawAttrs, RawElement, RawNode, Rel, Shape, ShapeList,
    VsdxHeld,
};
use diacraft_native::fragment::OBJECTS_SOURCE;
use diacraft_opc::name::{fold, resolve};

use super::Entry;
use crate::draw::Problem;
use crate::stencil::refs::relationships_in;
use given::Given;

/// The most steps the walk for the relationships of a page or of a copy takes.
const MAX_STEPS: u64 = 60_000_000;

/// The relationships that the shapes of a copy name, and the parts they lead to.
#[derive(Clone, Debug, Default)]
pub(super) struct HeldObjects {
    /// The part the page had when the shapes were copied, which the `Id`s of its shapes belong to.
    page_part: Option<Arc<str>>,
    rows: Vec<Rel>,
    parts: Vec<Arc<Part>>,
}

/// What a shape that comes to another page says of the part its `Id`s belong to.
#[derive(Clone, Copy)]
enum Says {
    /// Nothing: the page has a part, and they are of it.
    Nothing,
    /// The part of the page it came from: the page has none.
    Source,
}

/// What tells a relationship from the others: its part, folded, and its `Id` in lower case.
pub(super) type Key = (String, String);

impl HeldObjects {
    /// What the shapes of `entries`, copied from page `page` of `doc`, need. Nothing, and no walk, for a drawing whose package holds no object.
    pub(super) fn of(doc: &Document, page: u32, entries: &[Entry]) -> HeldObjects {
        // The first of an `Id` stands, as the reader takes it.
        let leads: HashMap<Key, &Rel> = doc
            .vsdx
            .iter()
            .flat_map(|held| held.rels.iter().rev())
            .filter(|row| is_lead(&row.kind))
            .map(|row| (key(&row.source, &row.id), row))
            .collect();
        if leads.is_empty() {
            return HeldObjects::default();
        }
        let page_part = doc.page(page).and_then(|page| page.part_name.clone());
        let shapes = ShapeList::from_vec(entries.iter().map(|entry| Arc::clone(&entry.shape)).collect());
        let around = doc.page(page).map(|page| around_shapes(&page.ext)).unwrap_or_default();
        let rows: Vec<Rel> =
            named(&shapes, &around, page_part.as_deref()).iter().filter_map(|key| leads.get(key)).map(|row| Rel::clone(row)).collect();
        let parts = if rows.is_empty() { Vec::new() } else { diacraft_vsdx::held_with(doc, &rows) };
        HeldObjects { page_part, rows, parts }
    }

    /// The relationships of the copy that go to another page with a shape: those whose document the copy holds, and those that lead to an address.
    pub(super) fn whole(&self) -> HashSet<Key> {
        let held: HashSet<String> = self.parts.iter().map(|part| fold(&part.name)).collect();
        let is_whole = |row: &&Rel| row.external || leads_to(row).is_some_and(|name| held.contains(&name));
        self.rows.iter().filter(is_whole).map(|row| key(&row.source, &row.id)).collect()
    }

    /// The part that the `Id`s of `shape`, a shape of the copy, belong to.
    pub(super) fn source_of<'s>(&'s self, shape: &'s Shape) -> Option<&'s str> {
        self.page_part.as_deref().or(shape.rel_source())
    }

    /// Gives page `page` of `doc` the relationships that it lacks and that a copy of `entries` names, and `doc` the parts they lead to, and notes them as named. `elsewhere` says that the page is not
    /// the one the shapes were copied from. → the entries, where their shapes have other `Id`s or say another part.
    pub(super) fn give(&self, doc: &mut Document, page: u32, entries: &[Entry], elsewhere: bool) -> Result<Option<Vec<Entry>>, Problem> {
        if self.rows.is_empty() {
            return Ok(None);
        }
        let held = doc.vsdx.clone().unwrap_or_default();
        let own = doc.page(page).and_then(|page| page.part_name.clone());
        let (parts, renamed) = self.lacking(doc);
        if doc.parts.len().saturating_add(parts.len()) > MAX_PARTS {
            return Err(Problem::failed(format!("a drawing holds at most {MAX_PARTS} parts of its package")));
        }
        // The rows of a page with no part are those of the page it is a copy of, but for the rows that came from another drawing, which are of no page.
        let shared = own.as_deref().or(Some(OBJECTS_SOURCE).filter(|source| self.rows.iter().all(|row| &*row.source == *source)));
        let mut given = Given::new(doc, &held.rels, page, shared.filter(|_| elsewhere));
        let mut ids: HashMap<Key, String> = HashMap::new();
        let mut named: Vec<(Arc<str>, Arc<str>)> = Vec::with_capacity(self.rows.len());
        for held in &self.rows {
            let source = own.clone().unwrap_or_else(|| Arc::clone(&held.source));
            let target = target_from(held, &source, &renamed);
            let row = given.row(Rel { source, target, ..held.clone() })?;
            if !row.1.eq_ignore_ascii_case(&held.id) {
                ids.insert(key(&held.source, &held.id), row.1.to_string());
            }
            named.push(row);
        }
        let rows = given.into_rows();
        for (source, id) in named {
            doc.named_leads.note(&source, &id);
        }
        for part in parts {
            doc.parts.push(part);
        }
        if !rows.is_empty() {
            let mut more = VsdxHeld::clone(&held);
            more.rels.extend(rows);
            doc.vsdx = Some(Arc::new(more));
        }
        if ids.is_empty() && !elsewhere {
            return Ok(None);
        }
        let says = elsewhere.then_some(if own.is_some() { Says::Nothing } else { Says::Source });
        let entry = |entry: &Entry| -> Result<Entry, Problem> {
            let shape = self.dressed(&entry.shape, &ids, says, 0)?.unwrap_or_else(|| Arc::clone(&entry.shape));
            Ok(Entry { shape, ..entry.clone() })
        };
        entries.iter().map(entry).collect::<Result<Vec<Entry>, Problem>>().map(Some)
    }

    /// The parts of the copy that `doc` lacks, and the new name of each whose own another part of `doc` has by now, by its folded name.
    fn lacking(&self, doc: &Document) -> (Vec<Arc<Part>>, HashMap<String, String>) {
        let there: HashMap<String, &Arc<Part>> =
            doc.parts.iter().filter(|part| part.format == Format::Vsdx).map(|part| (fold(&part.name), part)).collect();
        let lacking: Vec<&Arc<Part>> =
            self.parts.iter().filter(|part| there.get(&fold(&part.name)).is_none_or(|held| held.bytes != part.bytes)).collect();
        let mut names: HashSet<String> = there.keys().cloned().chain(self.parts.iter().map(|part| fold(&part.name))).collect();
        let mut renamed: HashMap<String, String> = HashMap::new();
        for part in lacking.iter().filter(|part| there.contains_key(&fold(&part.name))) {
            if let Some(name) = free_name(&part.name, &mut names) {
                renamed.insert(fold(&part.name), name);
            }
        }
        let moved = |part: &Part| -> Arc<Part> {
            let name: Arc<str> = renamed.get(&fold(&part.name)).map_or_else(|| Arc::clone(&part.name), |name| Arc::from(name.as_str()));
            let rels =
                part.rels.iter().map(|row| Rel { source: Arc::clone(&name), target: target_from(row, &name, &renamed), ..row.clone() }).collect();
            Arc::new(Part { name, rels: Arc::new(rels), ..part.clone() })
        };
        let parts = lacking.into_iter().map(|part| if renamed.is_empty() { Arc::clone(part) } else { moved(part) }).collect();
        (parts, renamed)
    }

    /// `shape` with the relationship `Id`s that `ids` names changed, and those of its members, and with what `says` has it say of the part they belong to; `None` when nothing of it changes.
    fn dressed(&self, shape: &Shape, ids: &HashMap<Key, String>, says: Option<Says>, depth: usize) -> Result<Option<Arc<Shape>>, Problem> {
        if depth >= MAX_SHAPE_DEPTH {
            return Err(Problem::failed("shapes are nested too deeply"));
        }
        let mut changed: Option<Shape> = None;
        if let Some(source) = self.source_of(shape).filter(|_| names_a_relationship(shape)) {
            let mut copy = shape.clone();
            if !ids.is_empty() {
                let new = |id: &str| ids.get(&key(source, id)).map(String::as_str);
                if let Some(foreign) = &shape.foreign {
                    let mut data = ForeignData::clone(foreign);
                    if let Some(id) = data.rel_id.as_deref().and_then(new) {
                        data.rel_id = Some(Arc::from(id));
                    }
                    data.passthrough = nodes_with_ids(&data.passthrough, &new);
                    copy.foreign = Some(Arc::new(data));
                }
                copy.passthrough = nodes_with_ids(&shape.passthrough, &new);
            }
            match says {
                Some(Says::Source) => copy.set_rel_source(Some(source)),
                Some(Says::Nothing) => copy.set_rel_source(None),
                None => {}
            }
            changed = Some(copy);
        }
        let members: Vec<Option<Arc<Shape>>> =
            shape.children.iter().map(|member| self.dressed(member, ids, says, depth.saturating_add(1))).collect::<Result<_, _>>()?;
        if members.iter().any(Option::is_some) {
            let members = shape.children.iter().zip(members).map(|(was, now)| now.unwrap_or_else(|| Arc::clone(was)));
            changed.get_or_insert_with(|| shape.clone()).children = ShapeList::from_vec(members.collect());
        }
        Ok(changed.map(Arc::new))
    }
}

/// Whether the shape itself, and not a member of it, names a relationship that leads to more than a picture it holds whole.
fn names_a_relationship(shape: &Shape) -> bool {
    shape.relies_on_relationship()
        || shape.foreign.as_ref().is_some_and(|data| relationships_in(&data.attrs, &data.passthrough) > 0)
        || relationships_in(&shape.raw, &shape.passthrough) > 0
}

pub(super) fn key(source: &str, id: &str) -> Key {
    (fold(source), id.to_ascii_lowercase())
}

/// The relationships that the shapes of `list` name, each once, in the order met. `around` is what the elements round them declare, and `own` the part of their page.
fn named(list: &ShapeList, around: &[&RawAttrs], own: Option<&str>) -> Vec<Key> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut room = MAX_STEPS;
    // (A walk that does not come to its end has named no less than it found: what a paste cannot give stays with the picture.)
    each_named_id(list, around, Care::Named, &mut room, &mut |shape, id| {
        if let Some(source) = own.or(shape.rel_source()) {
            let key = key(source, id);
            if seen.insert(key.clone()) {
                found.push(key);
            }
        }
    });
    found
}

/// Where a relationship leads: the folded name of a part, or the address outside.
fn leads_to(row: &Rel) -> Option<String> {
    if row.external { Some(row.target.to_string()) } else { resolve(&row.source, &row.target).map(|name| fold(&name)) }
}

/// The target of `row` as a relationship of the part `source` says it: as it is when nothing of it changed, else the name of the part from the root, the new one when `renamed` has one.
fn target_from(row: &Rel, source: &str, renamed: &HashMap<String, String>) -> Arc<str> {
    let Some(name) = resolve(&row.source, &row.target).filter(|_| !row.external) else { return Arc::clone(&row.target) };
    match renamed.get(&fold(&name)) {
        Some(new) => Arc::from(new.as_str()),
        None if fold(source) == fold(&row.source) => Arc::clone(&row.target),
        None => Arc::from(name),
    }
}

/// The name of a part with the first number before its extension that makes it none of `names`, which are folded and take it.
fn free_name(name: &str, names: &mut HashSet<String>) -> Option<String> {
    // Among as many numbers as there are names, one is free.
    let free = (2..=names.len().saturating_add(2)).map(|n| numbered(name, n)).find(|name| !names.contains(&fold(name)))?;
    names.insert(fold(&free));
    Some(free)
}

/// The name of a part with the number `n` before its extension.
fn numbered(name: &str, n: usize) -> String {
    let folder = name.rfind('/').map_or(0, |at| at.saturating_add(1));
    match name.rfind('.').filter(|dot| *dot > folder) {
        Some(dot) => format!("{}-{n}{}", name.get(..dot).unwrap_or(name), name.get(dot..).unwrap_or_default()),
        None => format!("{name}-{n}"),
    }
}

/// Kept markup with each relationship `Id` that `new` changes written so.
fn nodes_with_ids<'n>(kept: &Passthrough, new: &impl Fn(&str) -> Option<&'n str>) -> Passthrough {
    let nodes = kept.iter().map(|placed| Placed { after: placed.after, node: node_with_ids(&placed.node, new) });
    Passthrough::from_nodes(nodes.collect())
}

fn node_with_ids<'n>(node: &RawNode, new: &impl Fn(&str) -> Option<&'n str>) -> RawNode {
    let RawNode::Element(element) = node else { return node.clone() };
    let is_an_id = |name: &str| name.split_once(':').is_some_and(|(prefix, _)| prefix != "xmlns");
    let attrs = element.attrs.iter().map(|(name, value)| (name, new(value).filter(|_| is_an_id(name)).unwrap_or(value)));
    RawNode::Element(RawElement {
        name: Arc::clone(&element.name),
        attrs: RawAttrs::from_pairs(attrs),
        children: element.children.iter().map(|child| node_with_ids(child, new)).collect(),
    })
}
