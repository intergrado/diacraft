//! The package entries that go with a deleted element (delete): each entry that the element or anything it holds
//! names, when no other element of the drawing names it, with the manifest rows of each, and nothing else. That is an object's folder (`draw:object`) or file (`draw:object-ole`), the image that
//! stands for it, the picture of a picture frame and the preview of a table. A picture that was replaced goes as a deleted one's does: its element goes and another is written.
//!
//! **A reference is an `href` attribute** the scan noted (`scan::HrefAt`), and it names an entry by the name it spells once it is percent-decoded, a leading `./` and a trailing `/` taken off, or by
//! the name as written when the package holds no such entry. What anything outside the deleted elements names stays, in `content.xml` or in `styles.xml` (a background or the picture of a fill is
//! a reference), in either spelling, and so does what no element named: an entry another program left is not known to be the drawing's. **A folder goes only with the object that names it**, and never
//! `Pictures/` or `ObjectReplacements/`, which hold the pictures of many. **Nothing structural is ever removed**, whatever a hostile `href` says: not `mimetype`, the four XML parts,
//! `manifest.rdf`, `META-INF/`, `Thumbnails/`, `Configurations2/`, `Basic/` or `Scripts/`.

use std::collections::{HashMap, HashSet};

use diacraft_doc::package::makes_the_package;

use crate::package::percent_decode;
use crate::unshown::spellings;
use crate::write::markup::scan::{Holder, HrefAt};

/// What the deleted shapes of one part are: the references the part holds, and which shapes of each page are gone (by the page's index in the
/// part's scan, then the shape's ordinal; index 0 is the page).
pub(crate) struct PartRefs<'a> {
    pub hrefs: &'a [HrefAt],
    pub gone: &'a HashMap<u32, Vec<bool>>,
    /// The frames whose pictures the save took out, by page and ordinal: their `draw:image` is gone, and nothing else of them.
    pub unpictured: &'a [(u32, u32)],
}

/// The entries a delete drops and the rows that name them.
#[derive(Debug, Default)]
pub(crate) struct Doomed {
    /// The names of the entries to leave out.
    pub entries: HashSet<String>,
    /// The manifest rows to take out, by their paths as the manifest may write them (a folder's with its slash and without).
    pub rows: HashSet<String>,
}

/// The names the package keeps whatever a reference says.
pub(crate) fn structural(name: &str) -> bool {
    makes_the_package(name)
}

/// An `href` as the name it spells: percent-decoded, with a leading `./` and a trailing `/` taken off.
pub(crate) fn normalised(href: &str) -> String {
    let decoded = percent_decode(href);
    let name = decoded.strip_prefix("./").unwrap_or(&decoded);
    name.trim_end_matches('/').to_owned()
}

/// Whether the reference lies in a deleted shape.
fn is_gone(refs: &PartRefs<'_>, h: &HrefAt) -> bool {
    if h.shape != 0 && h.holder == Holder::Image && h.page.is_some_and(|page| refs.unpictured.contains(&(page, h.shape))) {
        return true;
    }
    h.shape != 0 && h.page.and_then(|p| refs.gone.get(&p)).and_then(|flags| flags.get(h.shape as usize)).copied().unwrap_or(false)
}

/// Whether `name` is a folder that holds the pictures of many shapes, which no one of them owns.
fn is_shared_folder(name: &str) -> bool {
    matches!(name, "Pictures" | "ObjectReplacements")
}

/// Whether one of `named` is `entry` or a folder that it is in.
pub(crate) fn is_named(named: &HashSet<String>, entry: &str) -> bool {
    named.contains(entry) || entry.match_indices('/').any(|(at, _)| entry.get(..at).is_some_and(|folder| named.contains(folder)))
}

/// The entries of the package that the deleted shapes of `parts` take with them. `names` are the names of every entry, sorted.
pub(crate) fn doomed(parts: &[PartRefs<'_>], names: &[&str]) -> Doomed {
    // What the deleted shapes name, and whether as an object, which may be a folder.
    let mut candidates: HashMap<&str, bool> = HashMap::new();
    for part in parts {
        for h in part.hrefs.iter().filter(|h| is_gone(part, h)) {
            *candidates.entry(h.href.as_str()).or_default() |= matches!(h.holder, Holder::Object | Holder::Ole);
        }
    }
    let mut out = Doomed::default();
    if candidates.is_empty() {
        return out;
    }
    // What the rest of the drawing still names, in either part.
    let kept: HashSet<String> = parts.iter().flat_map(|p| p.hrefs.iter().filter(|h| !is_gone(p, h)).flat_map(|h| spellings(&h.href))).collect();
    for (href, object) in candidates {
        // The first of the two names that the package holds is the one the reader takes.
        let held = spellings(href).into_iter().find_map(|name| {
            let found = entries_of(&name, object, names);
            (!found.is_empty()).then_some((name, found))
        });
        let Some((name, found)) = held.filter(|(name, _)| !structural(name)) else { continue };
        let goes = |entry: &&str| !is_named(&kept, entry.trim_end_matches('/'));
        let whole = found.iter().all(&goes);
        let is_folder = found.iter().any(|entry| **entry != *name);
        for entry in found.into_iter().filter(goes) {
            out.entries.insert(entry.to_owned());
            // The row of the folder's own entry is the folder's, whose turn is below.
            if entry.strip_suffix('/') != Some(name.as_str()) {
                out.rows.insert(entry.to_owned());
            }
        }
        // The folder's own row, written with its slash or without, once nothing is left in it.
        if is_folder && whole {
            out.rows.insert(format!("{name}/"));
            out.rows.insert(name);
        }
    }
    out
}

/// The entries of `names`, sorted, that the name `name` stands for: the file of that name and, for an `object`, those in the folder of that name (the folder's own entry, named with its slash,
/// among them).
pub(crate) fn entries_of<'n>(name: &str, object: bool, names: &[&'n str]) -> Vec<&'n str> {
    let mut found: Vec<&'n str> = Vec::new();
    if object && !name.is_empty() && !is_shared_folder(name) {
        let folder = format!("{name}/");
        let start = names.partition_point(|n| *n < folder.as_str());
        found.extend(names.get(start..).unwrap_or_default().iter().take_while(|n| n.starts_with(&folder)));
    }
    if let Some(file) = names.binary_search(&name).ok().and_then(|at| names.get(at).copied()) {
        found.push(file);
    }
    found
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/bookkeeping/objects/tests.rs"]
mod tests;
