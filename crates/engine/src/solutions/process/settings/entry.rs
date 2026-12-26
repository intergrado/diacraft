//! An entry of the drawing's data: the element made of settings, and the settings read from one.

use std::sync::Arc;

use diacraft_bpmn::model::{NamedRoot, Of, Part, RootRef, Settings};
use diacraft_container::xml::{El, Node};
use diacraft_doc::{DIACRAFT_URN, RawAttrs, RawElement, RawNode, local_name};
use diacraft_sheetxml::passthrough::{all_attrs, node_to_tree, raw_node, to_tree};

use super::named::{LEADS, LEADS_TO};

/// The names of the elements.
pub(super) const ENTRY: &str = "entry";
pub(super) const PART: &str = "part";
pub(super) const ATTRIBUTES: &str = "attributes";
pub(super) const CONTENT: &str = "content";
pub(super) const DETAILS: &str = "details";

/// The attribute of an entry that names it.
pub(super) const KEY: &str = "key";

/// The attributes of a part: the word of what it stands on, and the place and the kind of the definition of an event.
pub(super) const OF: &str = "of";
pub(super) const PLACE: &str = "n";
pub(super) const KIND: &str = "kind";
/// The name of the element that the details were read from, and what the drawing gave for a name that the file says too.
pub(super) const WAS: &str = "was";
pub(super) const BESIDE: &str = "beside";

/// The attribute of a `names` element with the id that the details say.
const ID: &str = "id";

/// The entry of `settings`, without its key. The default namespace on it is DiaCraft's, so no name in it needs a prefix that one of a setting could clash with. A root element stands in it by the
/// key of its entry, so one that has a place alone does not.
pub(super) fn made_of(settings: &Settings) -> RawElement {
    let parts = settings.parts.iter().map(part);
    element(ENTRY, [("xmlns", DIACRAFT_URN)], parts.chain(settings.names.iter().filter_map(leads)).collect())
}

/// `entry`, which has no key, under `key`.
pub(super) fn keyed(entry: RawElement, key: &str) -> RawElement {
    let attrs = RawAttrs::from_pairs(entry.attrs.iter().chain([(KEY, key)]));
    RawElement { attrs, ..entry }
}

fn part(part: &Part) -> RawNode {
    let place = if let Of::Definition { n, .. } = part.of { Some(n.to_string()) } else { None };
    let mut attrs = vec![(OF, part.of.word())];
    attrs.extend(place.as_deref().map(|place| (PLACE, place)));
    attrs.extend(part.of.kind_word().map(|kind| (KIND, kind)));
    attrs.extend(part.was.as_deref().map(|was| (WAS, was)));
    attrs.extend(part.beside.as_deref().map(|beside| (BESIDE, beside)));
    let mut children = Vec::new();
    if !part.attributes.is_empty() {
        let given = part.attributes.iter().map(|(name, value)| (name.as_str(), value.as_str()));
        children.push(RawNode::Element(element(ATTRIBUTES, given, Vec::new())));
    }
    if !part.content.is_empty() {
        children.push(RawNode::Element(element(CONTENT, [], kept(&part.content))));
    }
    if let Some(details) = &part.details {
        let given = details.attrs.iter().map(|(name, value)| (name.as_str(), value.as_str()));
        children.push(RawNode::Element(element(DETAILS, given, kept(&details.children))));
    }
    RawNode::Element(element(PART, attrs, children))
}

fn leads(name: &NamedRoot) -> Option<RawNode> {
    let RootRef::Key(key) = &name.root else { return None };
    Some(RawNode::Element(element(LEADS, [(ID, &*name.id), (LEADS_TO, &**key)], Vec::new())))
}

fn element<'a>(name: &str, attrs: impl IntoIterator<Item = (&'a str, &'a str)>, children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs), children }
}

/// `nodes` as they come back from a file: text and CDATA side by side are one text, and a text of no characters is none. So a setting makes the same entry whichever way it was written. The walk
/// goes as deep as the settings do, which their reader bounds.
pub(super) fn kept(nodes: &[Node]) -> Vec<RawNode> {
    let mut found = Vec::with_capacity(nodes.len());
    let mut text = String::new();
    for node in nodes {
        if let Node::Text(more) | Node::CData(more) = node {
            text.push_str(more);
            continue;
        }
        put_text(&mut found, &mut text);
        found.push(match node {
            Node::El(el) => RawNode::Element(RawElement { name: Arc::from(el.name.as_str()), attrs: all_attrs(el), children: kept(&el.children) }),
            other => raw_node(other),
        });
    }
    put_text(&mut found, &mut text);
    found
}

/// Adds `text` to `nodes`, when it has a character, and empties it.
fn put_text(nodes: &mut Vec<RawNode>, text: &mut String) {
    if !text.is_empty() {
        nodes.push(RawNode::Text(Arc::from(text.as_str())));
        text.clear();
    }
}

/// The settings that `entry` holds, which stands in the elements `around`, the outermost first. A part of a word that this build does not know is passed over, and so is all else that it does
/// not know: the entry keeps it.
pub(super) fn read(entry: &RawElement, around: &[&RawElement]) -> Settings {
    let around: Vec<&RawElement> = around.iter().copied().chain([entry]).collect();
    let parts = ours(entry, PART, &around).filter_map(|part| {
        let of = Of::of_word(part.attrs.get(OF)?, part.attrs.get(PLACE), part.attrs.get(KIND))?;
        let around: Vec<&RawElement> = around.iter().copied().chain([part]).collect();
        let attributes = ours(part, ATTRIBUTES, &around).next().into_iter().flat_map(|held| held.attrs.iter());
        let content = ours(part, CONTENT, &around).next().into_iter().flat_map(|held| held.children.iter());
        let attributes = attributes.map(|(name, value)| (name.to_owned(), value.to_owned())).collect();
        let details = ours(part, DETAILS, &around).next().map(|held| El { name: DETAILS.to_owned(), ..to_tree(held) });
        let (was, beside) = (part.attrs.get(WAS).map(Arc::from), part.attrs.get(BESIDE).map(Arc::from));
        Some(Part { attributes, content: content.map(node_to_tree).collect(), details, was, beside, ..Part::new(of) })
    });
    let names = ours(entry, LEADS, &around).filter_map(|held| {
        let (id, key) = (held.attrs.get(ID)?, held.attrs.get(LEADS_TO)?);
        Some(NamedRoot { id: id.into(), root: RootRef::Key(key.into()) })
    });
    Settings { parts: parts.collect(), names: names.collect() }
}

/// The elements called `name` directly in `el` that are DiaCraft's. `around` are the elements that they stand in, the outermost first and `el` the last.
pub(super) fn ours<'a>(el: &'a RawElement, name: &'static str, around: &[&RawElement]) -> impl Iterator<Item = &'a RawElement> {
    el.children.iter().filter_map(move |node| match node {
        RawNode::Element(child) if is_called(child, name, around) => Some(child),
        _ => None,
    })
}

/// Whether `el`, which stands in the elements `around`, the outermost first, is DiaCraft's element `name`: the nearest declaration of its prefix says so, or there is none and it has the prefix of
/// the outermost, whose declaration may stand further out.
pub(super) fn is_called(el: &RawElement, name: &str, around: &[&RawElement]) -> bool {
    if local_name(&el.name) != name {
        return false;
    }
    let own = prefix(el);
    let declaration = own.map_or_else(|| "xmlns".to_owned(), |prefix| format!("xmlns:{prefix}"));
    let declared = std::iter::once(el).chain(around.iter().rev().copied()).find_map(|el| el.attrs.get(&declaration));
    declared.map_or_else(|| around.first().is_some_and(|outermost| prefix(outermost) == own), |space| space == DIACRAFT_URN)
}

fn prefix(el: &RawElement) -> Option<&str> {
    el.name.split_once(':').map(|(prefix, _)| prefix)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/settings/entry/tests.rs"]
mod tests;
