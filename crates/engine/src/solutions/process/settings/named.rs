//! What a save leaves out: the entries that nothing in the drawing names. So what a deleted shape held is in no file, while the open drawing keeps it for Undo.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, RawAttrs, RawElement, RawNode};
use diacraft_native::fragment::SETTINGS_CHILD;

use super::Store;
use super::entry::{ENTRY, KEY, is_called, ours};
use super::holder::holders;

/// The element of an entry that leads to another entry, and its attribute with the key of that one.
pub(super) const LEADS: &str = "names";
pub(super) const LEADS_TO: &str = "entry";

/// `doc` as a save writes it. `filed` is the drawing as its file holds it, when it has one, and `is_edited` says whether the drawing was changed since. One that was not is written with the entries
/// that its file has, whoever made that. An edited one is written without those that nothing names, and so is every later save, for the open drawing has them still.
pub(crate) fn to_save<'d>(doc: &'d Document, filed: Option<&Document>, is_edited: bool) -> Cow<'d, Document> {
    let is_as_filed = |filed: &Document| match (&filed.diacraft, &doc.diacraft) {
        (Some(filed), Some(held)) if Arc::ptr_eq(filed, held) => true,
        _ => filed.diacraft_child_as_given(SETTINGS_CHILD) == doc.diacraft_child_as_given(SETTINGS_CHILD),
    };
    if !is_edited && filed.is_some_and(is_as_filed) { Cow::Borrowed(doc) } else { without_unnamed(doc) }
}

/// [`to_save`] of a drawing that is shared with the save.
#[must_use]
pub(crate) fn to_save_shared(doc: Arc<Document>, filed: Option<&Document>, is_edited: bool) -> Arc<Document> {
    let less = match to_save(&doc, filed, is_edited) {
        Cow::Owned(less) => Some(less),
        Cow::Borrowed(_) => None,
    };
    less.map_or(doc, Arc::new)
}

/// `reading`, what the file that a save of `drawing` wrote reads as, with every entry that `drawing` holds: the open drawing keeps those that are not in the file.
#[must_use]
pub(crate) fn with_entries_of(mut reading: Document, drawing: &Document) -> Document {
    let held = drawing.diacraft_child_as_given(SETTINGS_CHILD);
    if let Some(held) = held.filter(|held| reading.diacraft_child_as_given(SETTINGS_CHILD) != Some(held)) {
        // (Refused only for data of a version this build does not change, which the file holds as the drawing does.)
        reading.set_diacraft_child_as_given(SETTINGS_CHILD, Some(held.children.clone()));
    }
    reading
}

/// `doc` without the entries that no shape, page or resource of it and not the document itself names, and that no entry which one of them names leads to. A drawing that has no such entry is no copy.
/// All else in the element of the entries stays, and the element goes when nothing is left in it.
fn without_unnamed(doc: &Document) -> Cow<'_, Document> {
    let (Some(data), Some(list)) = (doc.diacraft.as_deref(), doc.diacraft_child_as_given(SETTINGS_CHILD)) else { return Cow::Borrowed(doc) };
    let named = named(doc);
    // Of two entries with one key the second is named by nobody.
    let mut seen: HashSet<&str> = HashSet::new();
    let mut stays = |node: &RawNode| match node {
        RawNode::Element(el) if is_called(el, ENTRY, &[data, list]) => {
            el.attrs.get(KEY).and_then(|key| named.get(key)).is_some_and(|key| seen.insert(key))
        }
        _ => true,
    };
    let kept: Vec<RawNode> = list.children.iter().filter(|node| stays(node)).cloned().collect();
    if kept.len() == list.children.len() {
        return Cow::Borrowed(doc);
    }
    let mut less = doc.clone();
    less.set_diacraft_child_as_given(SETTINGS_CHILD, left_of(list, kept));
    Cow::Owned(less)
}

/// `children`, what is left of the element `list` of the entries: `None` when it then says nothing, and it goes.
pub(super) fn left_of(list: &RawElement, children: Vec<RawNode>) -> Option<Vec<RawNode>> {
    let is_blank = |node: &RawNode| matches!(node, RawNode::Text(text) if text.trim().is_empty());
    let is_empty = children.iter().all(is_blank) && list.attrs.iter().all(|(name, _)| name == "xmlns" || name.starts_with("xmlns:"));
    (!is_empty).then_some(children)
}

/// The keys of the entries of `doc` that are to be kept: those that its holders name, and those that these lead to.
fn named(doc: &Document) -> HashSet<&str> {
    reached(&Store::of(doc), holders(doc).map(|(_, key)| key))
}

/// `keys` and the keys of the entries that these lead to, one after the other, each once.
pub(super) fn reached<'a>(store: &Store<'a>, keys: impl IntoIterator<Item = &'a str>) -> HashSet<&'a str> {
    let mut reached: HashSet<&str> = keys.into_iter().collect();
    let mut open: Vec<&str> = reached.iter().copied().collect();
    while let Some(key) = open.pop() {
        let Some(entry) = store.entries.get(key).copied() else { continue };
        open.extend(leads(store, entry).into_iter().filter(|key| reached.insert(key)));
    }
    reached
}

/// The keys that the `names` of `entry`, one of `store`, lead to.
pub(super) fn leads<'a>(store: &Store<'a>, entry: &'a RawElement) -> Vec<&'a str> {
    let around: Vec<&RawElement> = store.around.iter().copied().chain([entry]).collect();
    ours(entry, LEADS, &around).filter_map(|leads| leads.attrs.get(LEADS_TO)).collect()
}

/// The keys of `wanted` that `source` has and those that these lead to, each after those that it leads to. A ring of `names`, which no reader makes, is cut where it closes.
pub(super) fn after_their_names<'a>(source: &Store<'a>, wanted: &[&str]) -> Vec<&'a str> {
    let (mut order, mut met) = (Vec::new(), HashSet::new());
    let mut open: Vec<(&'a str, bool)> = wanted.iter().rev().filter_map(|key| Some((*source.entries.get_key_value(*key)?.0, false))).collect();
    while let Some((key, is_after)) = open.pop() {
        if is_after {
            order.push(key);
            continue;
        }
        if !met.insert(key) {
            continue;
        }
        let Some(entry) = source.entries.get(key).copied() else { continue };
        open.push((key, true));
        let next = leads(source, entry).into_iter().rev().filter(|next| source.entries.contains_key(next));
        open.extend(next.map(|next| (next, false)));
    }
    order
}

/// `entry`, which stands in the elements `around`, the outermost first, without its key, and with each `names` that leads to an entry that has another key now leading to that key.
pub(super) fn renamed(entry: &RawElement, around: &[&RawElement], keys: &HashMap<&str, Arc<str>>) -> RawElement {
    let around: Vec<&RawElement> = around.iter().copied().chain([entry]).collect();
    let children = entry.children.iter().map(|node| match node {
        RawNode::Element(el) if is_called(el, LEADS, &around) => RawNode::Element(led_to(el, keys)),
        other => other.clone(),
    });
    let attrs = RawAttrs::from_pairs(entry.attrs.iter().filter(|(name, _)| *name != KEY));
    RawElement { name: Arc::clone(&entry.name), attrs, children: children.collect() }
}

/// `names` leading to the key that its entry has now.
fn led_to(names: &RawElement, keys: &HashMap<&str, Arc<str>>) -> RawElement {
    let attrs = names.attrs.iter().map(|(name, value)| {
        let value = if name == LEADS_TO { keys.get(value).map_or(value, |new| &**new) } else { value };
        (name, value)
    });
    RawElement { attrs: RawAttrs::from_pairs(attrs), ..names.clone() }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/settings/named/tests.rs"]
mod tests;
