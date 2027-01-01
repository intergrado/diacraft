//! What the settings of other programs and the technical details in a drawing give each element of a file, and what is told of them.
//!
//! The row of a shape, a page, a resource or the document names an entry of the drawing's data. The data is read once and each entry once, and what names one entry shares one [`Arc`]. The
//! writer of `diacraft-bpmn` puts the parts of an entry on their elements. **A setting or a detail may hold a password**: no case here holds a value, a text or the name of an element of one.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::KEEP_LIMITS;
use diacraft_bpmn::model::Settings;
use diacraft_bpmn::write::model::{File, Key};
use diacraft_bpmn::write::{Details, Kept, first_holder};
use diacraft_doc::{Document, Page};

use super::details;
use super::flows::Flows;
use super::left_out::Look;
use super::own::walk;
use super::page_read::PageRead;
use super::pools::Pools;
use super::shape_words::ShapeWords;
use super::things::Things;
use super::{Pages, pages_asked};
use crate::bpmnfile::written::{Class, Told};
use crate::draw::{Problem, Reader};
use crate::drawiofile::CASES_KEPT;
use crate::solutions::process::settings::{Holder, Store, holders};

/// The case of what the document's sheet holds: the drawing's own and each resource's.
const DRAWING: &str = "the drawing";

/// The entries of a drawing as the elements of a file ask for them.
struct Entries<'d> {
    store: Store<'d>,
    /// The key that each holder names.
    keys: HashMap<Holder, &'d str>,
    /// The entries read, `None` for a key that no entry has.
    read: HashMap<&'d str, Option<Arc<Settings>>>,
    /// The holders whose entry an element of the file has.
    taken: HashSet<Holder>,
}

/// The holders whose settings or details are not all in the file before it is written: their shape is not in it, their page holds none, or a detail no longer fits.
#[derive(Debug, Default)]
pub(super) struct Unwritten {
    settings: Vec<Key>,
    details: Vec<Key>,
}

impl<'d> Entries<'d> {
    fn of(doc: &'d Document) -> Entries<'d> {
        Entries { store: Store::of(doc), keys: holders(doc).collect(), read: HashMap::new(), taken: HashSet::new() }
    }

    /// The settings that `holder` names. `None` when it names none, or none that the drawing has, or one past the most entries of a drawing.
    fn take(&mut self, holder: Holder) -> Option<Arc<Settings>> {
        let key = *self.keys.get(&holder)?;
        if !self.read.contains_key(key) && self.read.len() >= KEEP_LIMITS.entries {
            return None;
        }
        let store = &self.store;
        let found = self.read.entry(key).or_insert_with(|| store.get(key).map(Arc::new)).clone()?;
        self.taken.insert(holder);
        Some(found)
    }

    /// The holders of the pages `pages` and of the drawing that have a key and no element of the file: those whose entry the drawing lacks, and those whose entry it has, of settings and of
    /// details.
    fn untaken(&self, pages: &HashSet<u32>) -> (Vec<Key>, Unwritten) {
        let (mut lacked, mut held) = (Vec::new(), Unwritten::default());
        // Whether each entry has settings and details, read once.
        let mut kinds: HashMap<&str, (bool, bool)> = HashMap::new();
        for (holder, key) in &self.keys {
            let is_asked = match holder {
                Holder::Document | Holder::Resource(_) => true,
                Holder::Page(page) | Holder::Shape { page, .. } => pages.contains(page),
            };
            if !is_asked || self.taken.contains(holder) {
                continue;
            }
            if !self.store.has(key) {
                lacked.push(key_of_holder(*holder));
                continue;
            }
            let (has_settings, has_details) =
                *kinds.entry(key).or_insert_with(|| self.store.get(key).map_or((true, false), |entry| kinds_of(&entry)));
            if has_settings {
                held.settings.push(key_of_holder(*holder));
            }
            if has_details {
                held.details.push(key_of_holder(*holder));
            }
        }
        (lacked, held)
    }
}

/// Whether `entry` has settings of other programs, or else something that this build does not know, and whether it has technical details.
fn kinds_of(entry: &Settings) -> (bool, bool) {
    let has_details = entry.parts.iter().any(|part| part.details.is_some());
    let has_settings = entry.parts.iter().any(|part| !part.attributes.is_empty() || !part.content.is_empty());
    (has_settings || !has_details && entry.names.is_empty(), has_details)
}

/// Gives each element, page and resource of `file`, and its root, the settings and details that the drawing keeps for them, and the file the root elements that they lead to. With `settings` off
/// those of other programs are left out. What a holder on the pages `asked` for names and the drawing lacks is told. → the holders whose settings or details are not all in the file, for [`tell`].
pub(super) fn fill(doc: &Document, asked: &Pages, settings: bool, file: &mut File, told: &mut Told) -> Result<Unwritten, Problem> {
    let mut entries = Entries::of(doc);
    if entries.keys.is_empty() {
        return Ok(Unwritten::default());
    }
    walk::each(file, |element| {
        if let Key::Shape { page, shape } = element.common.key
            && let Some(settings) = entries.take(Holder::Shape { page, id: shape })
        {
            element.common.settings = settings;
        }
        Ok(())
    })?;
    for page in &mut file.pages {
        if let Some(settings) = entries.take(Holder::Page(page.page)) {
            page.settings = settings;
        }
    }
    for resource in &mut file.resources {
        if let Key::Resource(number) = resource.key
            && let Some(settings) = entries.take(Holder::Resource(number))
        {
            resource.settings = settings;
        }
    }
    if let Some(settings) = entries.take(Holder::Document) {
        file.settings = settings;
    }
    let pages: HashSet<u32> = pages_asked(doc, asked).into_iter().map(|page| page.id).collect();
    let (lacked, mut held) = entries.untaken(&pages);
    count(doc, Class::SettingsMissing, lacked, told)?;
    held.details.extend(details::fit(&entries.store, file, settings)?);
    if !settings {
        held.settings.clear();
    }
    Ok(held)
}

/// Tells what became of the settings and the details in the file that was written: the namespaces of the settings in it, the holders whose settings are not all in it, the copies that name the
/// shape they were copied from, how many details it has, and the holders whose details are not all in it.
pub(super) fn tell(doc: &Document, unwritten: Unwritten, (kept, details): (&Kept, &Details), told: &mut Told) -> Result<(), Problem> {
    for namespace in &kept.namespaces {
        told.add(Class::SettingsWritten, namespace);
    }
    let mut left_out = unwritten.settings;
    left_out.extend_from_slice(&kept.left_out);
    count(doc, Class::SettingsLeftOut, left_out, told)?;
    count(doc, Class::SettingsNames, kept.given_up.clone(), told)?;
    told.add_counted(Class::DetailsWritten, details.written);
    let mut left_out = unwritten.details;
    left_out.extend_from_slice(&details.left_out);
    // A holder is told of once, however many of its details are left out and whoever saw it.
    let mut seen = HashSet::new();
    left_out.retain(|key| seen.insert(*key));
    count(doc, Class::DetailsLeftOut, left_out, told)
}

/// Counts each of `holders` in `class`, in the order. The first of them are named as the summary names shapes and pages, and the drawing once.
fn count(doc: &Document, class: Class, mut holders: Vec<Key>, told: &mut Told) -> Result<(), Problem> {
    holders.sort_by(|one, other| first_holder(*one, *other));
    let named = holders.len().min(CASES_KEPT);
    let mut names_drawing = false;
    for case in cases(doc, holders.get(..named).unwrap_or_default())? {
        match case {
            Some(case) => told.add(class, &case),
            None if !names_drawing => {
                names_drawing = true;
                told.add(class, DRAWING);
            }
            None => told.add_counted(class, 1),
        }
    }
    told.add_counted(class, u64::try_from(holders.len().saturating_sub(named)).unwrap_or(u64::MAX));
    Ok(())
}

/// What names each of `holders`, which are in the order, so that those of one page stand together and the page is read once. `None` for what the document's sheet holds.
fn cases(doc: &Document, holders: &[Key]) -> Result<Vec<Option<String>>, Problem> {
    let reader = Reader::new(doc);
    let mut cases = Vec::with_capacity(holders.len());
    for group in holders.chunk_by(|one, other| page_of(*one) == page_of(*other)) {
        match group.first().and_then(|key| page_of(*key)).and_then(|page| doc.page(page)) {
            Some(page) => cases_of_page(&reader, page, group, &mut cases)?,
            None => cases.extend(group.iter().map(|_| None)),
        }
    }
    Ok(cases)
}

/// What names each of `holders`, which are on `page`: a connector as the summary names a flow, another shape by its text or its master, and the page by its name.
fn cases_of_page<'d>(reader: &Reader<'d>, page: &'d Page, holders: &[Key], cases: &mut Vec<Option<String>>) -> Result<(), Problem> {
    let read = PageRead::read(reader, page)?;
    let pools = Pools::of(reader, &read, false);
    let (things, look) = (Things::of(&read), Look::of(&read));
    let flows = Flows::of(reader, &read, &pools, (&things, &look));
    cases.extend(holders.iter().map(|key| match key {
        Key::Shape { shape, .. } => {
            let flow = Some(flows.case_of(*shape)).filter(|case| !case.is_empty());
            Some(flow.unwrap_or_else(|| read.at(*shape).map(|at| ShapeWords::new(reader, at).case()).unwrap_or_default()))
        }
        _ => Some(page.name.to_string()),
    }));
    Ok(())
}

fn page_of(key: Key) -> Option<u32> {
    match key {
        Key::Diagram(page) | Key::Shape { page, .. } => Some(page),
        _ => None,
    }
}

/// The key of the file that stands for `holder` in the lists of the writer.
fn key_of_holder(holder: Holder) -> Key {
    match holder {
        Holder::Document => Key::Definitions,
        Holder::Resource(number) => Key::Resource(number),
        Holder::Page(page) => Key::Diagram(page),
        Holder::Shape { page, id } => Key::Shape { page, shape: id },
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/settings/tests.rs"]
mod tests;
