//! What comes into a drawing of the entries of a copy: which of them it has already, which it gets, and under which key.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::KEEP_LIMITS;
use diacraft_doc::{Document, RawElement, RawNode};
use diacraft_native::fragment::SETTINGS_CHILD;

use super::measure::{Weight, is_too_large, weight};
use crate::solutions::process::settings::entry;
use crate::solutions::process::settings::named::{after_their_names, leads, renamed};
use crate::solutions::process::settings::{Store, free_or_same, has_content_of, key};

/// What came.
#[derive(Debug, Default)]
pub(super) struct Arrived {
    /// The key that each entry that a pasted row may name has in the drawing now, by the key it had.
    pub(super) keys: HashMap<String, Arc<str>>,
    /// The keys, as they were, of the entries that did not wholly come: one of them is left out, or one that it leads to.
    pub(super) lacking: HashSet<String>,
}

/// Puts into `doc` the entries of `from` that `wanted`, keys that pasted rows name, and the `names` of them lead to. A drawing whose data is of another version takes none.
pub(super) fn take_in(doc: &mut Document, from: &Document, wanted: &[&str]) -> Arrived {
    let (arrived, new) = plan(doc, from, wanted);
    if !new.is_empty() {
        let held = doc.diacraft_child_as_given(SETTINGS_CHILD).map(|list| list.children.clone()).unwrap_or_default();
        let children = held.into_iter().chain(new.into_iter().map(RawNode::Element)).collect();
        doc.set_diacraft_child_as_given(SETTINGS_CHILD, Some(children));
    }
    arrived
}

/// What [`take_in`] puts into `doc` and says: the entries that are new to it, in the order of those of the copy.
fn plan(doc: &Document, from: &Document, wanted: &[&str]) -> (Arrived, Vec<RawElement>) {
    let (source, there) = (Store::of(from), Store::of(doc));
    let order = after_their_names(&source, wanted);
    let mut keys: HashMap<&str, Arc<str>> = HashMap::new();
    let mut made: HashMap<Arc<str>, RawElement> = HashMap::new();
    let mut new_keys: HashMap<&str, Arc<str>> = HashMap::new();
    let mut out: HashSet<&str> = HashSet::new();
    for old in order.iter().copied() {
        let Some(held) = source.entries.get(old).copied() else { continue };
        let entry = renamed(held, &source.around, &keys);
        let same = |key: &str| there.entries.get(key).copied().or_else(|| made.get(key)).map(|there| has_content_of(there, &entry));
        let (key, is_new) = match same(old) {
            None => (Arc::from(old), true),
            Some(true) => (Arc::from(old), false),
            Some(false) => free_or_same(&key::stamp(&entry).text(), same),
        };
        if is_new {
            if doc.diacraft_is_of_another_version() || is_too_large(held, &source.around) {
                out.insert(old);
                continue;
            }
            new_keys.insert(old, Arc::clone(&key));
            made.insert(Arc::clone(&key), entry::keyed(entry, &key));
        }
        keys.insert(old, key);
    }
    let (new, past) = within_all(&source, &there, &new_keys, &made);
    out.extend(keys.iter().filter(|(_, key)| past.contains(*key)).map(|(old, _)| *old));
    keys.retain(|_, key| !past.contains(key));
    // What leads to an entry that did not come did not wholly come itself. Each entry comes after those that it leads to.
    for old in order.iter().copied() {
        let lacks = source.entries.get(old).is_some_and(|entry| leads(&source, entry).iter().any(|next| out.contains(next)));
        if lacks {
            out.insert(old);
        }
    }
    // A row that names an entry the copy lacks still names one that the drawing has.
    for &key in wanted {
        if !source.entries.contains_key(key) && there.entries.contains_key(key) {
            keys.insert(key, Arc::from(key));
        }
    }
    let keys = keys.into_iter().map(|(old, new)| (old.to_owned(), new)).collect();
    (Arrived { keys, lacking: out.into_iter().map(str::to_owned).collect() }, new)
}

/// Those of `made`, the entries that are new to the drawing `there`, that fit into the limits of all entries, in the order that `source` holds them: from the first that does not fit, every later
/// one is left out. → the entries, and the keys of those left out.
fn within_all(
    source: &Store<'_>,
    there: &Store<'_>,
    new_keys: &HashMap<&str, Arc<str>>,
    made: &HashMap<Arc<str>, RawElement>,
) -> (Vec<RawElement>, HashSet<Arc<str>>) {
    let mut count = there.entries.len();
    let mut used = there.in_order().fold(Weight::default(), |sum, (_, entry)| sum.plus(weight(entry)));
    let (mut new, mut past, mut is_full) = (Vec::new(), HashSet::new(), false);
    for (old, _) in source.in_order() {
        let Some((key, entry)) = new_keys.get(old).and_then(|key| Some((key, made.get(key)?))) else { continue };
        let with = used.plus(weight(entry));
        is_full = is_full || count >= KEEP_LIMITS.entries || !with.fits();
        if is_full {
            past.insert(Arc::clone(key));
            continue;
        }
        used = with;
        count = count.saturating_add(1);
        new.push(entry.clone());
    }
    (new, past)
}
