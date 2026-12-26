//! The settings of other programs and the technical details of the standard that a BPMN file holds, kept in the drawing with the shape, the page, the resource or the document that they stand on.
//!
//! They wait here while the shapes are made. Then one pass puts all of them into DiaCraft's data and gives each holder the row that names its entry: the root elements that no diagram shows come
//! first, from those that name nothing on, so that each name can say the key of the entry that it leads to.

use std::mem::take;
use std::sync::Arc;

use diacraft_bpmn::Notes;
use diacraft_bpmn::model::{NamedRoot, Of, Page, Part, Root, RootRef, Settings};
use diacraft_bpmn::notes::class;
use diacraft_container::xml::Node;
use diacraft_doc::Document;
use diacraft_sheetxml::passthrough::{element_bytes, element_cost};

use super::roles::Listed;
use crate::draw::container::swimlane::Created;
use crate::graphpage::{Meter, NoMemory};
use crate::solutions::process::settings::{Holder, Store, name_entries};

/// What the model holds for a holder: its entry, without what the file says in it, and its row.
const HOLDER_BYTES: usize = 2_048;

/// What it holds for an item of a setting beside its text: an element, an attribute, a text or a comment.
const ITEM_BYTES: usize = 96;

/// The longest line of root elements that name one another, one after the other, whose names the drawing follows. BPMN's own kinds are four deep at most.
const MOST_LAYERS: usize = 16;

/// The settings of a file, each with what of the drawing holds them.
#[derive(Debug, Default)]
pub(super) struct Found {
    held: Vec<(Holder, Settings)>,
    roots: Vec<Root>,
}

/// The shapes made of a page, by their `ID`s, each list in the order of the page's.
pub(super) struct Made<'a> {
    pub(super) page: u32,
    pub(super) pools: &'a [Created],
    pub(super) nodes: &'a [u32],
    pub(super) links: &'a [u32],
    /// One for each connector that has an envelope.
    pub(super) envelopes: &'a [u32],
}

impl Found {
    /// Takes the settings of the root of the file.
    pub(super) fn take_document(&mut self, settings: Settings) {
        self.add(Holder::Document, settings);
    }

    /// Takes the root elements that no diagram shows.
    pub(super) fn take_roots(&mut self, roots: Vec<Root>) {
        self.roots = roots;
    }

    /// Takes the settings of the resources of the file, for the resources of `listed` that they became. Of two that became one the first with settings has them.
    pub(super) fn take_resources(&mut self, settings: impl IntoIterator<Item = Settings>, listed: &Listed) {
        for (place, settings) in settings.into_iter().enumerate() {
            let Some(holder) = listed.number(place).map(Holder::Resource) else { continue };
            if !self.held.iter().any(|(held, _)| *held == holder) {
                self.add(holder, settings);
            }
        }
    }

    /// Takes the settings of `page` and of all that is on it out of it, for the page and the shapes that `made` tells of.
    pub(super) fn take_page(&mut self, page: &mut Page, made: &Made<'_>) {
        let shape = |id: &u32| Holder::Shape { page: made.page, id: *id };
        self.add(Holder::Page(made.page), take(&mut page.settings));
        for (pool, made) in page.pools.iter_mut().zip(made.pools) {
            self.add(shape(&made.frame), take(&mut pool.settings));
            for (lane, id) in pool.lanes.iter_mut().zip(&made.lanes) {
                self.add(shape(id), take(&mut lane.settings));
            }
        }
        for (node, id) in page.nodes.iter_mut().zip(made.nodes) {
            self.add(shape(id), take(&mut node.settings));
        }
        for (link, id) in page.links.iter_mut().zip(made.links) {
            self.add(shape(id), take(&mut link.settings));
        }
        let envelopes = page.links.iter_mut().filter_map(|link| link.envelope.as_mut());
        for (envelope, id) in envelopes.zip(made.envelopes) {
            self.add(shape(id), take(&mut envelope.settings));
        }
    }

    fn add(&mut self, holder: Holder, mut settings: Settings) {
        settings.parts.retain(|part| !part.is_empty());
        if !settings.parts.is_empty() || !settings.names.is_empty() {
            self.held.push((holder, settings));
        }
    }

    /// Puts all of them into `doc`: an entry for each content, and a row for each holder. A file with no settings leaves the drawing as it is.
    pub(super) fn put(self, doc: &mut Document) {
        let roots = add_roots(doc, &self.roots);
        let (holders, mut settings): (Vec<Holder>, Vec<Settings>) = self.held.into_iter().unzip();
        settings.iter_mut().for_each(|settings| lead(settings, &roots));
        let keys = Store::add(doc, &settings);
        let named: Vec<(Holder, Arc<str>)> = holders.into_iter().zip(keys).collect();
        name_entries(doc, &named);
    }
}

/// Gives `doc` an entry for each of `roots`, those that name nothing first. A ring of names, and a line of them longer than [`MOST_LAYERS`], goes in at last with the names that no entry answers to left
/// out. → the key of each, by its place among them; none when the data is of another version, which is not changed.
fn add_roots(doc: &mut Document, roots: &[Root]) -> Vec<Option<Arc<str>>> {
    let mut keys = vec![None; roots.len()];
    // How many of its names each still waits for, and which of the roots wait for each.
    let mut waits = vec![0_usize; roots.len()];
    let mut named_by: Vec<Vec<usize>> = vec![Vec::new(); roots.len()];
    for (at, root) in roots.iter().enumerate() {
        for named in &root.settings.names {
            if let RootRef::Place(to) = named.root
                && let (Some(wait), Some(waiting)) = (waits.get_mut(at), named_by.get_mut(to))
            {
                *wait = wait.saturating_add(1);
                waiting.push(at);
            }
        }
    }
    let mut ready: Vec<usize> = (0..roots.len()).filter(|at| waits.get(*at) == Some(&0)).collect();
    for _ in 0..MOST_LAYERS {
        if ready.is_empty() {
            break;
        }
        let made = add_layer(doc, roots, &mut keys, &ready);
        let mut next = Vec::new();
        for at in made.iter().flat_map(|at| named_by.get(*at).into_iter().flatten()) {
            let Some(wait) = waits.get_mut(*at) else { continue };
            *wait = wait.saturating_sub(1);
            if *wait == 0 {
                next.push(*at);
            }
        }
        ready = next;
    }
    let rest: Vec<usize> = (0..roots.len()).filter(|at| keys.get(*at).is_some_and(Option::is_none)).collect();
    add_layer(doc, roots, &mut keys, &rest);
    keys
}

/// Gives `doc` the entries of the roots at `places` among `roots`, and notes their keys in `keys`. → the places that got one.
fn add_layer(doc: &mut Document, roots: &[Root], keys: &mut [Option<Arc<str>>], places: &[usize]) -> Vec<usize> {
    let given: Vec<(usize, Settings)> = places
        .iter()
        .filter_map(|&at| {
            let mut settings = roots.get(at)?.settings.clone();
            lead(&mut settings, keys);
            Some((at, settings))
        })
        .collect();
    let (places, settings): (Vec<usize>, Vec<Settings>) = given.into_iter().unzip();
    let made = Store::add(doc, &settings);
    let mut done = Vec::with_capacity(made.len());
    for (at, key) in places.into_iter().zip(made) {
        if let Some(held) = keys.get_mut(at) {
            *held = Some(key);
            done.push(at);
        }
    }
    done
}

/// Makes each name of `settings` that says a place among the roots say the key of its entry instead. One that leads to none goes.
fn lead(settings: &mut Settings, keys: &[Option<Arc<str>>]) {
    let names = take(&mut settings.names);
    let led = names.into_iter().filter_map(|named| {
        let RootRef::Place(at) = named.root else { return Some(named) };
        let key = keys.get(at)?.clone()?;
        Some(NamedRoot { id: named.id, root: RootRef::Key(key) })
    });
    settings.names = led.collect();
}

/// Says beside the name of the process of a page, when the file gives it another than the diagram, what the drawing gives for it, which is the name of the page.
pub(super) fn beside_page(settings: &mut Settings, page: &str) {
    let processes = settings.parts.iter_mut().filter(|part| part.of == Of::Process && part.beside.is_some());
    processes.for_each(|part| part.beside = Some(page.into()));
}

/// Says beside the name of the root of the file the Title that the drawing has. The Title is the name of the file: a root that is called the same has no detail in that, and `notes`
/// counts one less.
pub(super) fn beside_title(settings: &mut Settings, title: &str, notes: &mut Notes) {
    for part in settings.parts.iter_mut().filter(|part| part.of == Of::Element) {
        let Some(details) = &mut part.details else { continue };
        let Some(name) = details.attr("name") else { continue };
        if name.trim() != title.trim() {
            part.beside = Some(title.into());
            continue;
        }
        details.attrs.retain(|(name, _)| name != "name");
        part.beside = None;
        // What is left may be the prefixes alone, which are there for others. A part without details does not say either what they were read from.
        if details.children.is_empty() && details.attrs.iter().all(|(name, _)| name.starts_with("xmlns")) {
            (part.details, part.was) = (None, None);
        }
        notes.take_back(class::DETAILS_KEPT);
    }
}

/// Charges `meter` for the settings of `page` and of all that is on it, before a shape is made.
pub(super) fn charge(page: &Page, meter: &mut Meter) -> Result<(), NoMemory> {
    let pools = page.pools.iter().flat_map(|pool| std::iter::once(&pool.settings).chain(pool.lanes.iter().map(|lane| &lane.settings)));
    let links = page.links.iter().flat_map(|link| std::iter::once(&link.settings).chain(link.envelope.as_ref().map(|envelope| &envelope.settings)));
    let nodes = page.nodes.iter().map(|node| &node.settings);
    std::iter::once(&page.settings).chain(pools).chain(nodes).chain(links).try_for_each(|settings| charge_one(settings, meter))
}

/// Charges `meter` for `settings`, as an entry of their own and with their row.
pub(super) fn charge_one(settings: &Settings, meter: &mut Meter) -> Result<(), NoMemory> {
    if settings.parts.iter().all(Part::is_empty) && settings.names.is_empty() {
        return Ok(());
    }
    meter.charge(HOLDER_BYTES.saturating_add(weight(settings)))
}

/// About what a copy of `settings` takes: the text of all that it holds, and a fixed cost for each item of it.
pub(super) fn weight(settings: &Settings) -> usize {
    // A name and a part are items of their own beside what they hold.
    let mut items = settings.names.len().saturating_add(settings.parts.len());
    let mut bytes = settings.names.iter().fold(0, |sum: usize, named| sum.saturating_add(named.id.len()));
    for part in &settings.parts {
        if let Some(details) = &part.details {
            (items, bytes) = (items.saturating_add(element_cost(details)), bytes.saturating_add(element_bytes(details)));
        }
        items = items.saturating_add(part.attributes.len());
        bytes = part.attributes.iter().fold(bytes, |sum, (name, value)| sum.saturating_add(name.len()).saturating_add(value.len()));
        for node in &part.content {
            let (more, text) = match node {
                Node::El(el) => (element_cost(el), element_bytes(el)),
                Node::Text(text) | Node::CData(text) | Node::Comment(text) => (1, text.len()),
                Node::Pi { target, data } => (1, target.len().saturating_add(data.len())),
            };
            (items, bytes) = (items.saturating_add(more), bytes.saturating_add(text));
        }
    }
    bytes.saturating_add(items.saturating_mul(ITEM_BYTES))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/settings/tests.rs"]
mod tests;
