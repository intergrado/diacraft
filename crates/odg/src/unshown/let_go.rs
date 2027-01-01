//! The drawing as a file is to hold it: without the entries of an OpenDocument package that a person deleted with the shape that named them.
//!
//! The session's drawing keeps every entry, so that an undo finds the files of a deleted object, and a save into another type of file takes the entries of the `.odg` the drawing stands on. Such a
//! save is given the drawing [`let_go`] makes of it. **It goes by what the shapes named when the drawing was read** ([`diacraft_doc::package::NamedLeads`]), and by nothing of the entry: one that a
//! shape named then and nothing of the drawing names now was let go, and one that no shape named is the file's own. In doubt an entry stays.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Format, Part, SharedVec};

use crate::unshown::{named_entries, spellings};
use crate::write::bookkeeping::objects::{entries_of, is_named, structural};

/// What a drawing let go of.
#[derive(Default)]
struct Gone {
    /// The names of the entries.
    entries: HashSet<String>,
    /// The names whose manifest rows go, each without the slash a folder's may end in.
    rows: HashSet<String>,
}

impl Gone {
    /// What `doc` holds of the entries that `noted` name and `named` do not.
    fn of(doc: &Document, noted: &HashSet<&str>, named: &HashSet<String>) -> Gone {
        let mut names: Vec<&str> = doc.parts.iter().filter(|part| part.format == Format::Odf).map(|part| &*part.name).collect();
        names.sort_unstable();
        let rows: HashSet<&str> =
            doc.ext.get().into_iter().flat_map(|data| data.odf.manifest_rows.iter()).map(|(name, _)| name.trim_end_matches('/')).collect();
        let mut gone = Gone::default();
        for said in noted {
            let both = spellings(said);
            if both.iter().any(|name| named.contains(name)) {
                continue;
            }
            // The first of the two names that the package holds is the one the reader takes.
            let held = both.into_iter().find_map(|name| {
                let found = entries_of(&name, true, &names);
                (!found.is_empty() || rows.contains(&*name)).then_some((name, found))
            });
            let Some((name, found)) = held.filter(|(name, _)| !structural(name)) else { continue };
            let stays = |entry: &&str| is_named(named, entry.trim_end_matches('/'));
            if !found.iter().any(stays) {
                gone.rows.insert(name);
            }
            gone.entries.extend(found.into_iter().filter(|entry| !stays(entry)).map(str::to_owned));
        }
        gone
    }

    fn takes_row(&self, name: &str) -> bool {
        self.rows.contains(name.trim_end_matches('/')) || self.entries.contains(name)
    }
}

/// `doc` as a file is to hold it, or `None` when nothing of it was let go. Every list that does not change is shared with `doc`.
///
/// What goes: each entry that a shape named when the drawing was read and that nothing names now, an object's folder with all that is in it, and the manifest rows of each. The parts that make the
/// package are never among them.
pub fn let_go(doc: &Document) -> Option<Document> {
    let noted: HashSet<&str> = doc.named_leads.entries()?.all().collect();
    if noted.is_empty() {
        return None;
    }
    let named = named_entries(doc)?;
    let gone = Gone::of(doc, &noted, &named);
    let rows_go = doc.ext.get().is_some_and(|data| data.odf.manifest_rows.iter().any(|(name, _)| gone.takes_row(name)));
    if gone.entries.is_empty() && !rows_go {
        return None;
    }
    let mut out = doc.clone();
    if !gone.entries.is_empty() {
        let stays = |part: &&Arc<Part>| part.format != Format::Odf || !gone.entries.contains(&*part.name);
        out.parts = SharedVec::from_vec(doc.parts.iter().filter(stays).map(Arc::clone).collect());
    }
    if rows_go {
        out.ext.make_mut().odf.manifest_rows.retain(|(name, _)| !gone.takes_row(name));
    }
    Some(out)
}
