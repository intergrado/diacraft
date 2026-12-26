//! The entries of an OpenDocument package that nothing names: a picture, or an object with its folder.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::TakenOut;
use diacraft_doc::{Document, Format, Part, SharedVec};

use super::walk::Names;
use crate::write::bookkeeping::objects::structural;

/// The media type of the file that holds an OLE object.
const OLE: &str = "application/vnd.sun.star.oleobject";

/// What an entry that nothing names is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnshownEntryKind {
    /// An embedded object, a folder with its entries or one file.
    Object,
    /// A picture.
    Picture,
}

/// One object or picture that nothing names, with the entries it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnshownEntry {
    pub kind: UnshownEntryKind,
    /// The entry's name, or the folder's.
    pub name: String,
    /// The bytes of its entries, without the picture that stands for it.
    pub bytes: u64,
    /// The names of the entries: the object's, and the picture that stands for it.
    entries: Vec<Arc<str>>,
}

/// Whether `doc` holds an entry that this could be asked about.
pub(super) fn candidates(doc: &Document) -> bool {
    let folders = object_folders(doc);
    doc.parts.iter().any(|part| unit_of(part, &folders).is_some())
}

/// The folders that are an object's: those with a `content.xml`, and those named as LibreOffice names one.
fn object_folders(doc: &Document) -> HashSet<&str> {
    let parts = doc.parts.iter().filter(|part| part.format == Format::Odf);
    parts
        .filter_map(|part| part.name.split_once('/'))
        .filter(|(folder, rest)| *rest == "content.xml" || folder.starts_with("Object "))
        .map(|(folder, _)| folder)
        .collect()
}

/// The name that stands for the thing `part` is an entry of; `None` for an entry that is no object's and no picture, and for the parts that make the package.
fn unit_of<'d>(part: &'d Part, folders: &HashSet<&str>) -> Option<&'d str> {
    if part.format != Format::Odf || structural(&part.name) {
        return None;
    }
    let (top, rest) = part.name.split_once('/').unwrap_or((&part.name, ""));
    if folders.contains(top) {
        return Some(top);
    }
    let picture = (top == "Pictures" || top == "ObjectReplacements") && !rest.is_empty();
    let object_file = rest.is_empty() && (top.starts_with("Object ") || &*part.media_type == OLE);
    (picture || object_file).then_some(&*part.name)
}

/// The objects and pictures of `doc` that no name of `names` leads to, each once, in the order of the parts.
pub(super) fn unshown(doc: &Document, names: &Names) -> Vec<UnshownEntry> {
    let folders = object_folders(doc);
    // Every name said, and every folder a name is in: each thing is then one look, however many names the drawing says.
    let said: HashSet<&str> =
        names.hrefs.iter().flat_map(|href| href.match_indices('/').map(|(at, _)| href.get(..at).unwrap_or_default()).chain([&**href])).collect();
    let mut out: Vec<UnshownEntry> = Vec::new();
    let mut at: HashMap<&str, usize> = HashMap::new();
    for part in doc.parts.iter() {
        let Some(unit) = unit_of(part, &folders) else { continue };
        if said.contains(unit) {
            continue;
        }
        let index = *at.entry(unit).or_insert_with(|| {
            let object = folders.contains(unit) || (!unit.starts_with("Pictures/") && !unit.starts_with("ObjectReplacements/"));
            let kind = if object { UnshownEntryKind::Object } else { UnshownEntryKind::Picture };
            out.push(UnshownEntry { kind, name: unit.to_owned(), bytes: 0, entries: Vec::new() });
            out.len().saturating_sub(1)
        });
        if let Some(item) = out.get_mut(index) {
            item.bytes = item.bytes.saturating_add(part.bytes.len() as u64);
            item.entries.push(Arc::clone(&part.name));
        }
    }
    join_replacements(out)
}

/// Puts the entry of each picture that stands for an object of `items` with the object's.
fn join_replacements(items: Vec<UnshownEntry>) -> Vec<UnshownEntry> {
    let objects: HashSet<String> = items.iter().filter(|item| item.kind == UnshownEntryKind::Object).map(|item| item.name.clone()).collect();
    let stands_for =
        |item: &UnshownEntry| item.name.strip_prefix("ObjectReplacements/").filter(|object| objects.contains(*object)).map(str::to_owned);
    let (standing, mut out): (Vec<_>, Vec<_>) = items.into_iter().partition(|item| stands_for(item).is_some());
    let places: HashMap<String, usize> = out.iter().enumerate().map(|(at, item)| (item.name.clone(), at)).collect();
    for replacement in standing {
        let object = stands_for(&replacement);
        if let Some(item) = object.and_then(|object| places.get(&object).and_then(|&at| out.get_mut(at))) {
            item.entries.extend(replacement.entries);
        }
    }
    out
}

/// Takes the entries of `items` out of `doc`, with the manifest rows of their folders, and records them in `taken`.
pub(super) fn take_out(doc: &mut Document, items: &[UnshownEntry], taken: &mut TakenOut) {
    let gone: HashSet<&str> = items.iter().flat_map(|item| item.entries.iter().map(|name| &**name)).collect();
    if gone.is_empty() {
        return;
    }
    let goes = |part: &Part| part.format == Format::Odf && gone.contains(&*part.name);
    taken.entries.extend(doc.parts.iter().filter(|part| goes(part)).map(Arc::clone));
    doc.parts = SharedVec::from_vec(doc.parts.iter().filter(|part| !goes(part)).map(Arc::clone).collect());
    let folders: HashSet<&str> = items.iter().filter(|item| item.kind == UnshownEntryKind::Object).map(|item| &*item.name).collect();
    let rows_of_folder = |name: &str| folders.contains(name.trim_end_matches('/'));
    if doc.ext.get().is_some_and(|data| data.odf.manifest_rows.iter().any(|(name, _)| rows_of_folder(name))) {
        doc.ext.make_mut().odf.manifest_rows.retain(|(name, _)| !rows_of_folder(name));
    }
}
