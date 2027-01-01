//! What `document.inspect` says of the settings of other programs that a drawing holds: how many elements hold them, how large they are and whose they are. What it says of
//! the technical details of BPMN files is in `details`.

mod details;

pub(crate) use details::{answer as details_answer, count as details_holders};

use std::collections::HashSet;

use diacraft_bpmn::is_foreign_element;
use diacraft_bpmn::model::{DETAIL_EXTENSIONS, is_of_another_program};
use diacraft_doc::{Document, RawElement, RawNode};
use serde_json::{Value, json};

use super::Store;
use super::entry::{ATTRIBUTES, CONTENT, DETAILS, PART, ours};
use super::holder::holders;
use super::holds;
use super::named::leads;
use super::said_name::{NO_NAMESPACE, said_name, without_user};
use crate::text::shown;

/// The most namespaces that the answer lists, and the most characters of each.
const MOST_NAMESPACES: usize = 20;
const MOST_CHARS: usize = 120;

/// What the settings add up to, taken one entry after the other: their bytes (the names, values and texts, and no declaration) and their namespaces, each once in the order of first use.
#[derive(Default)]
struct Tally<'a> {
    bytes: usize,
    namespaces: Vec<&'a str>,
    seen: HashSet<&'a str>,
}

impl<'a> Tally<'a> {
    /// Adds the settings of `entry`, which stands in the elements `around`, the outermost first.
    fn entry(&mut self, entry: &'a RawElement, around: &[&'a RawElement]) {
        let around: Vec<&'a RawElement> = around.iter().copied().chain([entry]).collect();
        for part in ours(entry, PART, &around) {
            let around: Vec<&'a RawElement> = around.iter().copied().chain([part]).collect();
            if let Some(held) = ours(part, ATTRIBUTES, &around).next() {
                self.attributes(held, &around);
            }
            if let Some(held) = ours(part, CONTENT, &around).next() {
                self.content(held, &around);
            }
            if let Some(held) = ours(part, DETAILS, &around).next() {
                self.within(held, &mut around.clone());
            }
        }
    }

    /// The settings that stand inside the details `el`, which stands in the elements `around`: the attributes of other programs and what the elements of the model have for them. The walk goes
    /// as deep as the details do, which their reader bounds.
    fn within(&mut self, el: &'a RawElement, around: &mut Vec<&'a RawElement>) {
        for (name, value) in el.attrs.iter().filter(|(name, _)| is_of_another_program(name)) {
            self.add(name.len().saturating_add(value.len()));
            if let Some((prefix, _)) = name.split_once(':') {
                self.namespace(space_of(prefix, el, around));
            }
        }
        around.push(el);
        for node in &el.children {
            match node {
                RawNode::Element(child) if &*child.name == DETAIL_EXTENSIONS => self.content(child, around),
                RawNode::Element(child) if child.name.starts_with("bpmn:") => self.within(child, around),
                _ => {}
            }
        }
        around.pop();
    }

    /// The attributes of other programs on `held`. `xml:` is no program.
    fn attributes(&mut self, held: &'a RawElement, around: &[&'a RawElement]) {
        for (name, value) in held.attrs.iter().filter(|(name, _)| !is_declaration(name)) {
            self.add(name.len().saturating_add(value.len()));
            if let Some((prefix, _)) = name.split_once(':').filter(|(prefix, _)| *prefix != "xml") {
                self.namespace(space_of(prefix, held, around));
            }
        }
    }

    /// The elements and comments in `held`.
    fn content(&mut self, held: &'a RawElement, around: &[&'a RawElement]) {
        let around: Vec<&'a RawElement> = around.iter().copied().chain([held]).collect();
        for node in &held.children {
            if let RawNode::Element(el) = node {
                let prefix = el.name.split_once(':').map_or("", |(prefix, _)| prefix);
                self.namespace(space_of(prefix, el, &around));
            }
            self.size(node);
        }
    }

    /// Adds the bytes of `node` and of all that is in it. The walk keeps its own stack.
    fn size(&mut self, node: &RawNode) {
        let mut open = vec![node];
        while let Some(node) = open.pop() {
            match node {
                RawNode::Element(el) => {
                    self.add(el.name.len());
                    for (name, value) in el.attrs.iter().filter(|(name, _)| !is_declaration(name)) {
                        self.add(name.len().saturating_add(value.len()));
                    }
                    open.extend(&el.children);
                }
                RawNode::Text(text) | RawNode::Comment(text) => self.add(text.len()),
                RawNode::Pi { target, data } => self.add(target.len().saturating_add(data.len())),
            }
        }
    }

    fn add(&mut self, bytes: usize) {
        self.bytes = self.bytes.saturating_add(bytes);
    }

    /// Notes the namespace `uri` of a setting, unless it is one of the standard's or DiaCraft's, which no other program owns.
    fn namespace(&mut self, uri: &'a str) {
        if is_foreign_element(uri) && self.seen.insert(uri) {
            self.namespaces.push(uri);
        }
    }
}

/// `bpmn_settings` of `document.inspect`: `{holders, bytes, programs, namespaces}`, `None` when nothing of the drawing holds a setting. `programs` counts the names of the namespaces
/// ([`said_name`]), all of them, and `namespaces` lists at most 20, each whole but for a name and password in an address,
/// cut and escaped.
pub(crate) fn answer(doc: &Document) -> Option<Value> {
    let store = Store::of(doc);
    let (holding, keys) = held(doc, &store, &holds::settings(&store));
    if holding == 0 {
        return None;
    }
    let mut tally = Tally::default();
    for entry in reached(&store, &keys) {
        tally.entry(entry, &store.around);
    }
    let programs: HashSet<String> = tally.namespaces.iter().map(|uri| said_name(uri)).collect();
    let listed = tally.namespaces.iter().copied().take(MOST_NAMESPACES);
    let listed: Vec<String> = listed.map(as_listed).collect();
    Some(json!({ "holders": holding, "bytes": tally.bytes, "programs": programs.len(), "namespaces": listed }))
}

/// How many elements of `doc` hold settings.
pub(crate) fn settings_holders(doc: &Document) -> usize {
    let store = Store::of(doc);
    held(doc, &store, &holds::settings(&store)).0
}

/// A namespace as the answer lists it: whole, but for a name and password in an address, cut and escaped.
fn as_listed(uri: &str) -> String {
    let kept = without_user(uri);
    shown(if uri.is_empty() { NO_NAMESPACE } else { &kept }, MOST_CHARS)
}

/// How many holders of `doc` name an entry among `wanted`, and the keys of those entries, each once, in the order of the holders.
fn held<'a>(doc: &'a Document, store: &Store<'a>, wanted: &HashSet<&str>) -> (usize, Vec<&'a str>) {
    let (mut count, mut keys, mut seen) = (0_usize, Vec::new(), HashSet::new());
    if store.entries.is_empty() {
        return (count, keys);
    }
    for (_, key) in holders(doc).filter(|(_, key)| wanted.contains(key)) {
        count = count.saturating_add(1);
        if seen.insert(key) {
            keys.push(key);
        }
    }
    (count, keys)
}

/// The entries that `keys` name and those that these lead to, each once, in the order of the keys.
fn reached<'a>(store: &Store<'a>, keys: &[&'a str]) -> Vec<&'a RawElement> {
    let (mut found, mut seen) = (Vec::new(), HashSet::new());
    for key in keys {
        let mut open = vec![*key];
        while let Some(key) = open.pop() {
            if !seen.insert(key) {
                continue;
            }
            if let Some(entry) = store.entries.get(key).copied() {
                found.push(entry);
                open.extend(leads(store, entry).into_iter().rev());
            }
        }
    }
    found
}

/// The namespace that `prefix` stands for on `el`, which stands in the elements `around`, the outermost first. An empty `prefix` is the default namespace, and nothing declared is no namespace.
fn space_of<'a>(prefix: &str, el: &'a RawElement, around: &[&'a RawElement]) -> &'a str {
    let declaration = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
    std::iter::once(el).chain(around.iter().rev().copied()).find_map(|el| el.attrs.get(&declaration)).unwrap_or_default()
}

fn is_declaration(name: &str) -> bool {
    name == "xmlns" || name.starts_with("xmlns:")
}
