//! The masters a formula names by `USE()`, and those they name in turn: the one walk of a paste and of a master brought from a stencil.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Links, Master, Sheet, Style};
use diacraft_vsdx::sheet_use_names;

/// The most masters named by `USE()` that a copy follows, one by way of another.
pub(crate) const MAX_PATTERNS: usize = 1_024;

/// The style sheets of a source by their `ID`, to look at the `USE()` calls of the styles that a sheet names and those above them.
#[derive(Default)]
pub(crate) struct StyleSheets {
    by_id: HashMap<u32, Arc<Style>>,
}

impl StyleSheets {
    /// The styles of `doc`, the first of two with one `ID` as everywhere.
    pub(crate) fn of(doc: &Document) -> StyleSheets {
        let mut by_id: HashMap<u32, Arc<Style>> = HashMap::with_capacity(doc.styles.len());
        for style in doc.styles.iter() {
            by_id.entry(style.id).or_insert_with(|| Arc::clone(style));
        }
        StyleSheets { by_id }
    }

    /// Adds the names that the `USE()` calls of `sheet` and of the styles it names, and those above them, give.
    pub(crate) fn add_sheet(&self, sheet: &Sheet, found: &mut BTreeSet<String>) {
        let mut seen: HashSet<u32> = HashSet::new();
        let mut pending: Vec<u32> = Vec::new();
        self.add_sheet_with(sheet, &mut seen, &mut pending, found);
    }

    fn add_sheet_with(&self, sheet: &Sheet, seen: &mut HashSet<u32>, pending: &mut Vec<u32>, found: &mut BTreeSet<String>) {
        sheet_use_names(sheet, found);
        push_links(sheet.links, seen, pending);
        while let Some(id) = pending.pop() {
            let Some(style) = self.by_id.get(&id) else { continue };
            sheet_use_names(&style.sheet, found);
            push_links(style.sheet.links, seen, pending);
        }
    }
}

fn push_links(links: Links, seen: &mut HashSet<u32>, pending: &mut Vec<u32>) {
    for id in [links.line, links.fill, links.text].into_iter().flatten() {
        if id != 0 && seen.insert(id) {
            pending.push(id);
        }
    }
}

/// The names that the `USE()` calls of `master` give: those of its page sheet, of its shapes, however deep, and of the style sheets they name.
pub(crate) fn use_names_of(master: &Master, styles: &StyleSheets) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut pending: Vec<u32> = Vec::new();
    styles.add_sheet_with(&master.sheet, &mut seen, &mut pending, &mut found);
    for (shape, _) in master.shapes.walk() {
        styles.add_sheet_with(&shape.sheet, &mut seen, &mut pending, &mut found);
    }
    found
}

/// The masters that `names` call and the masters of `started`, and every master these name in turn: their places in the source they are from, in its order. `find` gives the
/// place of the master a name calls, or none where that master is not to be followed, and `load` reads the master at a place, or none where it cannot be read. Each place is
/// read and looked into once. → none when more than `most` masters are looked into.
pub(crate) fn masters_called(
    names: BTreeSet<String>,
    started: Vec<usize>,
    most: usize,
    styles: &StyleSheets,
    mut find: impl FnMut(&str) -> Option<usize>,
    mut load: impl FnMut(usize) -> Option<Arc<Master>>,
) -> Option<BTreeSet<usize>> {
    let mut seen: HashSet<usize> = HashSet::new();
    let mut pending: Vec<usize> = started.into_iter().filter(|place| seen.insert(*place)).collect();
    let mut names: Vec<String> = names.into_iter().collect();
    let mut wanted = BTreeSet::new();
    let mut looked = 0_usize;
    while !pending.is_empty() || !names.is_empty() {
        for name in std::mem::take(&mut names) {
            if let Some(place) = find(&name)
                && seen.insert(place)
            {
                pending.push(place);
            }
        }
        for place in std::mem::take(&mut pending) {
            let Some(master) = load(place) else { continue };
            looked = looked.saturating_add(1);
            if looked > most {
                return None;
            }
            wanted.insert(place);
            names.extend(use_names_of(&master, styles));
        }
    }
    Some(wanted)
}
