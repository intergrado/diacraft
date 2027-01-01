//! The `page` entries of DiaCraft's document file that give a page rows of its `Layer` section, read ahead of the pages: a shape's layer is numbered by the rows its
//! page will have.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::Section;
use diacraft_sheetxml::passthrough::canonical_u32;

use super::{Held, delta_of};
use crate::error::OdgError;
use crate::ext::body::Sc;
use crate::read::Reader;

/// What was read ahead of the pages of the `page` entries that hold `Layer` rows.
#[derive(Default)]
pub(crate) struct PageEntries {
    /// What each such entry holds, by the entry's place among the root's children, for the apply to take.
    held: HashMap<usize, Held>,
    /// The `Layer` section of a page, by its name and its number among the pages of that name.
    pages: HashMap<(String, u32), Arc<Section>>,
    /// The `Layer` section of a background page, by the name of its master page.
    masters: HashMap<String, Arc<Section>>,
    /// How many pages of each name have been read.
    seen: HashMap<String, u32>,
}

impl PageEntries {
    /// Reads the `page` entries of the document file's `root` that hold `Layer` rows, each charged as it is read. The last entry of a page decides.
    pub(crate) fn read(r: &mut Reader<'_>, root: &El) -> Result<PageEntries, OdgError> {
        let sc = Sc::empty().enter(root);
        let mut out = PageEntries::default();
        for (place, node) in root.children.iter().enumerate() {
            let Node::El(child) = node else { continue };
            let csc = sc.enter(child);
            if !csc.is(child, "page") || child.attr("copy-of").is_some() || !holds_rows(child, &csc) {
                continue;
            }
            let held = delta_of(r, child, &csc)?;
            let section = held.1.iter().find(|s| s.name.as_str() == "Layer" && s.ix.is_none()).cloned();
            out.held.insert(place, held);
            let Some(section) = section else { continue };
            let key = child.attr("master").or_else(|| child.attr("name")).unwrap_or_default();
            r.take_items(1)?;
            r.take_bytes(key.len())?;
            if child.attr("master").is_some() {
                out.masters.insert(key.to_owned(), section);
            } else {
                let nth = child.attr("nth").and_then(canonical_u32).unwrap_or(1).max(1);
                out.pages.insert((key.to_owned(), nth), section);
            }
        }
        Ok(out)
    }

    /// The rows of the next page called `name`: it is the first of that name, or the one after those read before it.
    pub(crate) fn rows_of_page(&mut self, name: &str) -> Option<Arc<Section>> {
        if self.pages.is_empty() {
            return None;
        }
        let count = self.seen.entry(name.to_owned()).or_insert(0);
        *count = count.saturating_add(1);
        self.pages.get(&(name.to_owned(), *count)).cloned()
    }

    /// The rows of the background page of the master page `master`.
    pub(crate) fn rows_of_master(&self, master: &str) -> Option<Arc<Section>> {
        self.masters.get(master).cloned()
    }
}

/// Whether the entry `child` has a sheet with a section called `Layer`.
fn holds_rows(child: &El, sc: &Sc) -> bool {
    child.elements().any(|sheet| {
        let inner = sc.enter(sheet);
        inner.is(sheet, "sheet") && sheet.elements().any(|s| inner.enter(s).is(s, "Section") && s.attr("N") == Some("Layer"))
    })
}

/// What the `page` entry at `place` holds: what was read ahead of it, else it is read now.
pub(in crate::ext::docfile) fn delta(r: &mut Reader<'_>, place: usize, child: &El, sc: &Sc) -> Result<Held, OdgError> {
    match r.groups.page_entries.held.remove(&place) {
        Some(held) => Ok(held),
        None => delta_of(r, child, sc),
    }
}
