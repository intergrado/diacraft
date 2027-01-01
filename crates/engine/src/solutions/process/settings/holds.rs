//! Which entries hold settings of other programs and which hold technical details, in their own parts or in an entry that their `names` lead to.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{RawElement, RawNode};

use super::Store;
use super::entry::{ATTRIBUTES, BESIDE, CONTENT, DETAILS, PART, WAS, is_called, ours};
use super::less::{has_details_within, has_settings_within};
use super::named::{LEADS, leads};

/// The keys of the entries that hold settings of other programs.
pub(super) fn settings<'a>(store: &Store<'a>) -> HashSet<&'a str> {
    spread(store, |entry, around| {
        parts(entry, around).any(|(part, around)| {
            part.children.iter().any(|node| match node {
                RawNode::Element(el) if is_called(el, ATTRIBUTES, &around) || is_called(el, CONTENT, &around) => true,
                RawNode::Element(el) => is_called(el, DETAILS, &around) && has_settings_within(el),
                _ => false,
            })
        })
    })
}

/// The keys of the entries that hold technical details.
pub(super) fn details<'a>(store: &Store<'a>) -> HashSet<&'a str> {
    spread(store, |entry, around| {
        let around_entry: Vec<&RawElement> = around.iter().copied().chain([entry]).collect();
        ours(entry, LEADS, &around_entry).next().is_some()
            || parts(entry, around).any(|(part, around)| {
                part.attrs.get(WAS).is_some() || part.attrs.get(BESIDE).is_some() || ours(part, DETAILS, &around).any(has_details_within)
            })
    })
}

/// The parts of `entry`, which stands in the elements `around`, each with the elements that its children stand in.
fn parts<'a>(entry: &'a RawElement, around: &[&'a RawElement]) -> impl Iterator<Item = (&'a RawElement, Vec<&'a RawElement>)> {
    let around: Vec<&RawElement> = around.iter().copied().chain([entry]).collect();
    let found: Vec<&RawElement> = ours(entry, PART, &around).collect();
    found.into_iter().map(move |part| (part, around.iter().copied().chain([part]).collect()))
}

/// The keys of the entries of which `is_own` says so, and of those whose `names` lead to one of them, at any depth. A ring of `names` ends the walk too.
fn spread<'a>(store: &Store<'a>, is_own: impl Fn(&'a RawElement, &[&'a RawElement]) -> bool) -> HashSet<&'a str> {
    let mut back: HashMap<&str, Vec<&'a str>> = HashMap::new();
    let mut open = Vec::new();
    for (key, entry) in store.in_order() {
        for to in leads(store, entry) {
            back.entry(to).or_default().push(key);
        }
        if is_own(entry, &store.around) {
            open.push(key);
        }
    }
    let mut found: HashSet<&str> = open.iter().copied().collect();
    while let Some(key) = open.pop() {
        open.extend(back.get(key).into_iter().flatten().copied().filter(|from| found.insert(*from)));
    }
    found
}
