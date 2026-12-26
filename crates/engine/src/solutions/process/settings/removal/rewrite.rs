//! Putting in place of every entry what is left of it, under the key of its new content, and having each `names` and each row that led to one follow. So no key stays that was made of what was
//! taken out, which may have been a password.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RawElement, RawNode, RowKey, SheetRef, Value};
use diacraft_native::fragment::SETTINGS_CHILD;

use super::super::entry::{ENTRY, KEY, is_called, keyed};
use super::super::holder::{SECTION, naming_rows};
use super::super::less::without_names_to;
use super::super::named::{after_their_names, left_of, renamed};
use super::super::{Store, free_or_same, has_content_of, key, sheets};

/// What the entries of a drawing become.
struct Plan {
    /// The children of the element of the entries.
    children: Vec<RawNode>,
    moved: Moved,
}

/// What `less` makes of the entries of a drawing.
struct Entries<'a> {
    /// The key that each entry which is still there has now, by the one it had.
    now: HashMap<&'a str, Arc<str>>,
    gone: HashSet<&'a str>,
    /// The entries with a new content, by their keys.
    new: HashMap<Arc<str>, RawElement>,
}

/// What an entry has become, by the key it had: its key now, or `None` for one that is gone. An entry that did not change is not here.
type Moved = HashMap<String, Option<Arc<str>>>;

impl<'a> Entries<'a> {
    fn made(store: &Store<'a>, less: impl Fn(&RawElement, &[&RawElement]) -> Option<RawElement>) -> Entries<'a> {
        let mut made = Entries { now: HashMap::new(), gone: HashSet::new(), new: HashMap::new() };
        let keys: Vec<&str> = store.in_order().map(|(key, _)| key).collect();
        // Each entry after those that it leads to, so that its `names` say their keys when its own is made.
        for key in after_their_names(store, &keys) {
            let Some(held) = store.entries.get(key).copied() else { continue };
            let left = less(held, &store.around).and_then(|left| without_names_to(&left, &store.around, |to| made.gone.contains(to)));
            let Some(left) = left else {
                made.gone.insert(key);
                continue;
            };
            let now = made.keyed_again(store, key, held, renamed(&left, &store.around, &made.now));
            made.now.insert(key, now);
        }
        made
    }

    /// The key of `content`, what is left of the entry `held` of the key `key`.
    fn keyed_again(&mut self, store: &Store<'a>, key: &str, held: &RawElement, content: RawElement) -> Arc<str> {
        if has_content_of(held, &content) {
            return Arc::from(key);
        }
        let same = |key: &str| self.new.get(key).or_else(|| store.entries.get(key).copied()).map(|there| has_content_of(there, &content));
        let (now, is_new) = free_or_same(&key::stamp(&content).text(), same);
        if is_new {
            self.new.insert(Arc::clone(&now), keyed(content, &now));
        }
        now
    }

    /// What has become of each entry that is not as it was.
    fn moved(&self) -> Moved {
        let gone = self.gone.iter().map(|key| ((*key).to_owned(), None));
        let moved = self.now.iter().filter(|(old, now)| **old != &***now);
        gone.chain(moved.map(|(old, now)| ((*old).to_owned(), Some(Arc::clone(now))))).collect()
    }
}

/// Puts in place of every entry of `doc` what `less` makes of it, which answers `None` for one of which nothing is left. → whether anything changed.
pub(super) fn entries(doc: &mut Document, less: impl Fn(&RawElement, &[&RawElement]) -> Option<RawElement>) -> bool {
    let Some(plan) = planned(doc, less) else { return false };
    let left = doc.diacraft_child_as_given(SETTINGS_CHILD).and_then(|list| left_of(list, plan.children));
    doc.set_diacraft_child_as_given(SETTINGS_CHILD, left);
    follow(doc, &plan.moved);
    true
}

/// `None` when nothing of `doc` changes.
fn planned(doc: &Document, less: impl Fn(&RawElement, &[&RawElement]) -> Option<RawElement>) -> Option<Plan> {
    let list = doc.diacraft_child_as_given(SETTINGS_CHILD)?;
    let store = Store::of(doc);
    let entries = Entries::made(&store, less);
    let mut placed: HashSet<&str> = HashSet::new();
    let children: Vec<RawNode> = list
        .children
        .iter()
        .filter_map(|node| match node {
            RawNode::Element(el) if is_called(el, ENTRY, &store.around) => {
                // An entry without a key, or the second of one key, is named by nobody.
                let key = el.attrs.get(KEY).filter(|key| store.entries.get(*key).is_some_and(|first| std::ptr::eq(*first, el)))?;
                let now = entries.now.get(key)?;
                if &**now == key {
                    return Some(node.clone());
                }
                // Two that say the same now are one, and one that says what another said all along is that one.
                let (now, entry) = entries.new.get_key_value(now)?;
                placed.insert(now).then(|| RawNode::Element(entry.clone()))
            }
            other => Some(other.clone()),
        })
        .collect();
    (children != list.children).then(|| Plan { children, moved: entries.moved() })
}

/// Has every row of `doc` that names an entry of `moved` name it by its key now, and takes out the row of one that is gone.
fn follow(doc: &mut Document, moved: &Moved) {
    let found =
        sheets::with(doc, |sheet, is_document| naming_rows(sheet, is_document).any(|(_, key)| key.is_some_and(|key| moved.contains_key(key))));
    for at in found {
        let is_document = matches!(at, SheetRef::Document);
        let mut gone: HashSet<String> = HashSet::new();
        if let Some(mut counted) = doc.counted_mut(&at) {
            let rows: Vec<(String, Option<Arc<str>>)> =
                naming_rows(counted.sheet, is_document).filter_map(|(name, key)| Some((name.to_owned(), moved.get(key?)?.clone()))).collect();
            for (name, key) in rows {
                match key {
                    Some(key) => {
                        let addr = CellAddr::in_row(SECTION, None, RowKey::name(&name), "Value");
                        // The row is there with its cell: no limit of a sheet is in the way.
                        let _ = counted.set_cell(&addr, Cell::constant(Value::from_shared(key)).with_unit("STR"));
                    }
                    None => {
                        gone.insert(name);
                    }
                }
            }
        }
        if !gone.is_empty() {
            sheets::remove_rows(doc, &at, |name| gone.contains(name));
        }
    }
}
