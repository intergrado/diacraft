//! One prefix for all of BPSim in the data of a file.

use std::collections::BTreeSet;

use diacraft_doc::{RawAttrs, RawNode};

use crate::names::{BPSIM_URN, PREFIX, Space, declared, prefix, prefixed};
use crate::schema::EXPRESSION;
use crate::selection::Selection;
use crate::tree::{Element, Node};

/// Gives the elements of BPSim in `data` the prefix that DiaCraft writes, and the functions of a selection too. The declarations that give BPSim another prefix go, but for one that an
/// attribute, a value or a text still uses.
///
/// Data in which DiaCraft's prefix stands for something else keeps the prefixes it has: they say the same.
pub(super) fn settle(data: &mut Element) {
    let Some(others) = others(data) else { return };
    each(data, |el| {
        if el.space != Space::Bpsim {
            return;
        }
        if el.prefix() != PREFIX {
            el.name = prefixed(PREFIX, el.local()).into();
        }
        if el.is(EXPRESSION)
            && !el.unread
            && let Some(text) = el.attr("value").and_then(renamed)
        {
            el.set_attr("value", &text);
        }
    });
    let mut used = BTreeSet::new();
    if !others.is_empty() {
        each(data, |el| {
            for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
                note(prefix(name), &others, &mut used);
                words(value, &others, &mut used);
            }
            for node in &el.children {
                if let Node::Other(RawNode::Text(text)) = node {
                    words(text, &others, &mut used);
                }
            }
        });
    }
    each(data, |el| {
        if el.attrs.iter().any(|(name, uri)| goes(name, uri, &used)) {
            el.attrs = RawAttrs::from_pairs(el.attrs.iter().filter(|(name, uri)| !goes(name, uri, &used)));
        }
    });
}

/// The other prefixes that `data` gives BPSim. The default namespace is none of them, for no attribute and no text uses it. `None` when DiaCraft's own stands for another namespace in it.
fn others(data: &mut Element) -> Option<BTreeSet<String>> {
    let mut others = BTreeSet::new();
    let mut is_free = true;
    each(data, |el| {
        for (name, uri) in el.attrs.iter() {
            match declared(name) {
                Some(PREFIX) => is_free &= uri == BPSIM_URN,
                Some(prefix) if uri == BPSIM_URN && !prefix.is_empty() => {
                    others.insert(prefix.to_owned());
                }
                _ => {}
            }
        }
    });
    is_free.then_some(others)
}

/// Whether the attribute `name` is a declaration of BPSim whose prefix is none of those that are `used`.
fn goes(name: &str, uri: &str, used: &BTreeSet<String>) -> bool {
    uri == BPSIM_URN && declared(name).is_some_and(|prefix| !used.contains(prefix))
}

/// The selection `text` with DiaCraft's prefix before its functions, when they have another one.
fn renamed(text: &str) -> Option<String> {
    let function = text.split_once('(').map_or(text, |(function, _)| function);
    let (before, _) = function.trim_start().split_once(':')?;
    if before == PREFIX { None } else { Selection::read(text)?.write(PREFIX) }
}

/// Notes each of `others` that stands directly before a colon in `text`.
fn words(text: &str, others: &BTreeSet<String>, used: &mut BTreeSet<String>) {
    let is_of_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.');
    for (at, _) in text.match_indices(':') {
        let before = text.get(..at).and_then(|before| before.rsplit(|c: char| !is_of_name(c)).next());
        note(before.unwrap_or_default().trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '-' | '.')), others, used);
    }
}

fn note(prefix: &str, others: &BTreeSet<String>, used: &mut BTreeSet<String>) {
    if others.contains(prefix) && !used.contains(prefix) {
        used.insert(prefix.to_owned());
    }
}

/// Gives `data` and every element in it to `visit`. The elements that are open stand in a list, so the depth of the data is no depth of calls.
fn each(data: &mut Element, mut visit: impl FnMut(&mut Element)) {
    let mut open = vec![data];
    while let Some(el) = open.pop() {
        visit(el);
        open.extend(el.elements_mut());
    }
}
