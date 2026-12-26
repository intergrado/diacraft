//! A VSDX OLE object written as an ODF object frame.
//!
//! A shape from a VSDX file is a carried object when the four conditions hold: its `ForeignType` is `Object`, its `Rel` names an internal
//! `oleObject` part, that part is a compound file, and the one picture beside it is one DiaCraft tells by its bytes. Before the splice, [`carry`]
//! rewrites each such shape of the model as the frame an `.odg` reader would have made of it (`draw:object-ole` and `draw:image`), adds
//! the two entries (`Object N` and `ObjectReplacements/Object N`, N the lowest number above every one in use), and takes out the VSDX parts it
//! carried. `ShowAsIcon` and the draw aspect are not written.
//!
//! **A relationship may have users on two pages**: the shapes of a copied page say the part of the page they were copied from ([`diacraft_doc::Shape::rel_source`]). A relationship goes with its part only
//! when no shape without a frame names it any more ([`still_named`]): a shape of a background page or of a master, or one of a page that is no carried object.
//!
//! An object that is not carried is left as it is, and the plan refuses it in words. Every object looked at is a step charged first, and the walk of
//! a page's shapes is bounded by the model's depth. What the relationships and the parts say of the objects is indexed once, each of those walks charged: a page of
//! many objects does not look through them once for each.

mod walk;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{Care, each_named_id};
use diacraft_doc::{Document, Format, Part, PartRole, RawAttrs, RawElement, RawNode, Rel};

use crate::write::{WriteError, WriteWork};

use walk::Walk;

/// The media type R21 gives an object entry.
const OBJECT_MEDIA: &str = "application/vnd.sun.star.oleobject";

/// The namespace of `xlink:`.
const XLINK: &str = "http://www.w3.org/1999/xlink";

/// The most steps the walk of the shapes for the relationships they name takes: a shape, an attribute and an element of kept markup are one each.
const MAX_LOOKS: u64 = 60_000_000;

/// What [`carry`] made.
pub(crate) struct Carried {
    /// The model with the carried shapes rewritten, the entries added and the VSDX parts it carried taken out.
    pub doc: Document,
    /// The relationships that only the carried shapes named, which the plan does not count as held VSDX data.
    pub rels: HashSet<RelName>,
}

/// A relationship by its source part and its `Id`, both in lower case, as OPC compares them.
type RelName = (String, String);

/// The embedded compound file an internal `oleObject` relationship names, by its source part and its `Id` in lower case (as OPC compares them), as R19 asks it of
/// the part: a VSDX embedding, with exactly one internal picture beside it. `None` for a relationship that names none.
type Embedded<'a> = HashMap<(&'a str, String), Option<&'a Arc<Part>>>;

impl Carried {
    /// Whether the frames say what the relationship `rel` said, so that it is no held data.
    pub(super) fn replaces(&self, rel: &Rel) -> bool {
        self.rels.contains(&rel_name(&rel.source, &rel.id))
    }
}

/// The class of a compound file's root, as R22 writes it: `Some(None)` for a null class, `Some(Some("D1A0C0DE-..."))` for one, and `None` when the bytes are no compound file by R9
/// (the signature, the byte order mark, version 3 with sector shift 9 or version 4 with 12, a directory sector inside the bytes and a root entry of type 5).
pub(crate) fn compound_class(bytes: &[u8]) -> Option<Option<String>> {
    const SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    if bytes.get(..8)? != SIGNATURE || bytes.len() < 512 {
        return None;
    }
    let u16_at = |at: usize| -> Option<u16> { Some(u16::from_le_bytes([*bytes.get(at)?, *bytes.get(at + 1)?])) };
    let u32_at =
        |at: usize| -> Option<u32> { Some(u32::from_le_bytes([*bytes.get(at)?, *bytes.get(at + 1)?, *bytes.get(at + 2)?, *bytes.get(at + 3)?])) };
    let (version, order, shift) = (u16_at(0x1A)?, u16_at(0x1C)?, u16_at(0x1E)?);
    if order != 0xFFFE || !matches!((version, shift), (3, 9) | (4, 12)) {
        return None;
    }
    let sector = 1usize << shift;
    let first = usize::try_from(u32_at(0x30)?).ok()?;
    // Sector n starts at (n + 1) * the sector size; the root is the first entry of the first directory sector.
    let at = first.checked_add(1)?.checked_mul(sector)?;
    let entry = bytes.get(at..at.checked_add(128)?)?;
    if *entry.get(0x42)? != 5 {
        return None;
    }
    let clsid = entry.get(0x50..0x60)?;
    if clsid.iter().all(|b| *b == 0) {
        return Some(None);
    }
    // A CLSID is stored as a 4-byte, a 2-byte and a 2-byte little-endian number, then 8 bytes in order.
    let d1 = u32::from_le_bytes([clsid[0], clsid[1], clsid[2], clsid[3]]);
    let d2 = u16::from_le_bytes([clsid[4], clsid[5]]);
    let d3 = u16::from_le_bytes([clsid[6], clsid[7]]);
    Some(Some(format!(
        "{d1:08X}-{d2:04X}-{d3:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        clsid[8], clsid[9], clsid[10], clsid[11], clsid[12], clsid[13], clsid[14], clsid[15]
    )))
}

/// The part name a relationship target names, from the part the relationship comes from: absolute from the package's root, or relative to the source's folder, `.` and `..` resolved.
fn resolve(source: &str, target: &str) -> Option<String> {
    let mut path: Vec<&str> = Vec::new();
    if !target.starts_with('/') {
        path.extend(source.split('/').filter(|s| !s.is_empty()));
        path.pop();
    }
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                path.pop()?;
            }
            other => path.push(other),
        }
    }
    Some(format!("/{}", path.join("/")))
}

/// The index [`Walk`] finds its objects by, and the highest `N` of the model's own `Object N` entries (a folder or a file): one walk of the parts and one of the
/// relationships of the VSDX data, each charged.
fn indexed<'a>(doc: &'a Document, work: &mut WriteWork) -> Result<(Embedded<'a>, u64), WriteError> {
    let too_many = |max: usize| WriteError::Limit { what: "memory for the relationships and parts of the drawing", max: max as u64 };
    let parts = doc.parts.len();
    work.charge_steps(parts)?;
    let mut largest = 0u64;
    // The embeddings by name, the first of a name: `None` for one that has not exactly one internal picture beside it.
    let mut embeddings: HashMap<String, Option<&Arc<Part>>> = HashMap::new();
    embeddings.try_reserve(parts).map_err(|_| too_many(parts))?;
    for part in doc.parts.iter() {
        match part.format {
            Format::Odf => {
                let name = part.name.strip_prefix("ObjectReplacements/").unwrap_or(&part.name);
                let number = name.strip_prefix("Object ").and_then(|rest| rest.split(['/', '.']).next()?.parse::<u64>().ok());
                largest = largest.max(number.unwrap_or(0));
            }
            Format::Vsdx if part.role == PartRole::Embedding => {
                embeddings.entry(part.name.to_ascii_lowercase()).or_insert_with(|| {
                    let mut images = part.rels.iter().filter(|r| r.kind.ends_with("/image"));
                    matches!((images.next(), images.next()), (Some(image), None) if !image.external).then_some(part)
                });
            }
            _ => {}
        }
    }
    let rels = doc.vsdx.as_ref().map_or(&[][..], |held| held.rels.as_slice());
    work.charge_steps(rels.len())?;
    let mut embedded: Embedded<'a> = HashMap::new();
    for rel in rels.iter().filter(|r| !r.external && r.kind.ends_with("/oleObject")) {
        embedded.try_reserve(1).map_err(|_| too_many(rels.len()))?;
        embedded.entry((&*rel.source, rel.id.to_ascii_lowercase())).or_insert_with(|| {
            let name = resolve(&rel.source, &rel.target)?;
            embeddings.get(&name.to_ascii_lowercase()).copied().flatten()
        });
    }
    Ok((embedded, largest))
}

fn rel_name(source: &str, id: &str) -> RelName {
    (source.to_ascii_lowercase(), id.to_ascii_lowercase())
}

/// The relationships among `rels` that a shape of `doc` names and no frame stands for, by the part the shape means: that of its page or master, else the one it says. A frame stands for the
/// `Rel` of its shape, one of `framed`, and for nothing else the shape keeps. In doubt an attribute names a relationship ([`Care::MayBe`]): one too many costs its bytes, and one too few an
/// object.
fn still_named(doc: &Document, framed: &HashSet<usize>, rels: &HashSet<RelName>, work: &mut WriteWork) -> Result<HashSet<RelName>, WriteError> {
    let mut named = HashSet::new();
    let mut room = MAX_LOOKS;
    let pages = doc.pages.iter().map(|page| (page.part_name.as_deref(), &page.shapes));
    let masters = doc.masters.iter().map(|master| (master.part_name.as_deref(), &master.shapes));
    for (part, shapes) in pages.chain(masters) {
        let before = room;
        let whole = each_named_id(shapes, &[], Care::MayBe, &mut room, &mut |shape, id| {
            let own = shape.foreign.as_ref().and_then(|foreign| foreign.rel_id.as_deref());
            if framed.contains(&std::ptr::from_ref(shape).addr()) && own.is_some_and(|own| own.eq_ignore_ascii_case(id)) {
                return;
            }
            if let Some(name) = part.or(shape.rel_source()).map(|source| rel_name(source, id)).filter(|name| rels.contains(name)) {
                named.insert(name);
            }
        });
        if !whole {
            return Err(WriteError::Limit { what: "steps of the look for the embedded objects that the shapes name", max: MAX_LOOKS });
        }
        work.charge_steps(usize::try_from(before.saturating_sub(room)).unwrap_or(usize::MAX))?;
    }
    Ok(named)
}

/// An element made by hand: `name` with `attrs` and no children.
fn element(name: &str, attrs: &[(&str, &str)]) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() })
}

/// The model with each carried object of its pages written as an object frame (see the module documentation), or `None` when it holds none.
pub(super) fn carry(doc: &Document, work: &mut WriteWork) -> Result<Option<Carried>, WriteError> {
    if doc.vsdx.is_none() || !doc.parts.iter().any(|p| p.format == Format::Vsdx && p.role == PartRole::Embedding) {
        return Ok(None);
    }
    let (embedded, largest) = indexed(doc, work)?;
    let mut walk = Walk { embedded, largest, entries: Vec::new(), taken: HashSet::new(), rels: HashSet::new(), framed: HashSet::new() };
    let mut out = doc.clone();
    let mut any = false;
    for (at, page) in doc.pages.iter().enumerate() {
        if page.background {
            continue;
        }
        if let Some(shapes) = walk.shapes(&page.shapes, page.part_name.as_deref(), 0, work)?
            && let Some(slot) = out.pages.get_mut(at)
        {
            Arc::make_mut(slot).shapes = shapes;
            any = true;
        }
    }
    if !any {
        return Ok(None);
    }
    // A row that a shape without a frame names stays, and so does a part that a row that stays reaches: a master's shape, or a background page's, may name the object a shape of a page names.
    let named = still_named(&out, &walk.framed, &walk.rels, work)?;
    walk.rels.retain(|name| !named.contains(name));
    if let Some(held) = doc.vsdx.as_deref() {
        work.charge_steps(held.rels.len())?;
        let reached: HashSet<String> = held
            .rels
            .iter()
            .filter(|r| !r.external && !walk.rels.contains(&rel_name(&r.source, &r.id)))
            .filter_map(|r| resolve(&r.source, &r.target))
            .map(|name| name.to_ascii_lowercase())
            .collect();
        walk.taken.retain(|name| !reached.contains(&name.to_ascii_lowercase()));
    }
    // The VSDX parts that were carried are out; the model's entries for the frames are in.
    let kept: Vec<Arc<Part>> = out.parts.iter().filter(|p| !walk.taken.contains(&*p.name)).cloned().collect();
    let mut parts = kept;
    parts
        .try_reserve(walk.entries.len())
        .map_err(|_| WriteError::Limit { what: "memory for the package entries", max: walk.entries.len() as u64 })?;
    parts.extend(walk.entries.iter().cloned());
    out.parts = diacraft_doc::SharedVec::from_vec(parts);
    Ok(Some(Carried { doc: out, rels: walk.rels }))
}

/// **`doc` as the model writer's file holds it of the VSDX data that rides**: the VSDX parts [`carry`] takes out (a carried object's embedding is the file's own `Object N`, written as an
/// object frame), and the relationships that named them, out of the drawing; its shapes and the entries of the frames are left as they are. The drawing a person has keeps the embedding, and a save
/// into the file the model writer wrote must be given it the same way, or the splice finds a VSDX part riding that the file does not carry, counts it as an edit and writes the object a second time
/// in DiaCraft's own folder. `None` when the drawing holds no carried object. The walk is [`carry`]'s, charged to `work`.
pub(super) fn without_carried(doc: &Document, work: &mut WriteWork) -> Result<Option<Document>, WriteError> {
    let Some(carried) = carry(doc, work)? else { return Ok(None) };
    // The VSDX parts that are no longer in the model `carry` made are the ones it took.
    let kept: HashSet<&str> = carried.doc.parts.iter().filter(|p| p.format == Format::Vsdx).map(|p| &*p.name).collect();
    let mut out = doc.clone();
    out.parts =
        diacraft_doc::SharedVec::from_vec(doc.parts.iter().filter(|p| p.format != Format::Vsdx || kept.contains(&*p.name)).cloned().collect());
    if let Some(held) = out.vsdx.as_mut() {
        Arc::make_mut(held).rels.retain(|r| !carried.replaces(r));
    }
    Ok(Some(out))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/objects/tests.rs"]
mod tests;
