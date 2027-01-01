//! The list of a drawing's resources.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use super::MAX_RESOURCES;
use super::kind::Kind;
use super::names::{joined, judged, key, split};
use super::numbers::Numbers;
use super::resource::Resource;
use super::store::Stored;
use crate::draw::Problem;
use crate::error::shown;

/// The resources of a drawing, in the order of its list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct List {
    pub(crate) items: Vec<Resource>,
    /// How many rows the drawing keeps and the list leaves out: past the most, with no name in them, or with a number above the highest.
    pub(crate) left_out: usize,
    pub(super) numbers: Numbers,
    /// What else the joined row holds. It stays in it.
    rest: Vec<String>,
}

impl List {
    /// The list that `doc` holds. The numbered rows are the truth and the joined row gives the order. A name in the joined row alone is a role, with the number it gets when the list is next
    /// written, and one in a numbered row alone stands last.
    pub(crate) fn read(doc: &Document) -> List {
        List::of(&Stored::read(doc))
    }

    pub(super) fn of(stored: &Stored) -> List {
        let mut numbers = Numbers::new(stored.names.keys().copied().collect(), stored.counter.as_deref().and_then(|text| text.trim().parse().ok()));
        let mut left_out = stored.past;
        let mut rows: Vec<Resource> = Vec::new();
        let mut known: HashMap<String, usize> = HashMap::new();
        for (number, text) in &stored.names {
            let name = judged(text).ok().filter(|name| rows.len() < MAX_RESOURCES && !known.contains_key(&key(name)));
            let Some(name) = name else {
                left_out = left_out.saturating_add(1);
                continue;
            };
            known.insert(key(name), rows.len());
            let kind = stored.kinds.get(number).and_then(|kind| Kind::read(kind)).unwrap_or_default();
            rows.push(Resource { number: *number, name: name.to_owned(), kind, has_row: true });
        }
        let mut room = MAX_RESOURCES.saturating_sub(rows.len());
        let mut rows: Vec<Option<Resource>> = rows.into_iter().map(Some).collect();
        let (mut items, mut rest, mut met) = (Vec::new(), Vec::new(), HashSet::new());
        for name in split(stored.joined.as_deref().unwrap_or_default()) {
            if !met.insert(key(name)) {
                continue;
            }
            if let Some(row) = known.get(&key(name)).and_then(|place| rows.get_mut(*place)) {
                items.extend(row.take());
                continue;
            }
            let number = judged(name).ok().filter(|_| room > 0).and_then(|_| numbers.give());
            match number {
                Some(number) => {
                    room = room.saturating_sub(1);
                    items.push(Resource { number, name: name.to_owned(), kind: Kind::Role, has_row: false });
                }
                None => rest.push(name.to_owned()),
            }
        }
        items.extend(rows.into_iter().flatten());
        List { items, left_out, numbers, rest }
    }

    /// The resource called `name`, in any letter case.
    pub(crate) fn named(&self, name: &str) -> Option<&Resource> {
        let wanted = key(name);
        self.items.iter().find(|resource| key(&resource.name) == wanted)
    }

    /// `name` as the list spells it. Refused, in words, when the list lacks it.
    pub(crate) fn spelled(&self, name: &str) -> Result<&str, Problem> {
        let named = self.named(name).map(|resource| resource.name.as_str());
        named.ok_or_else(|| Problem::bad(format!("The drawing has no resource named {}. Add it under Process › Resources.", shown(name.trim()))))
    }

    /// Where the resource `number` stands in the list. Refused, in words, when there is none.
    pub(super) fn place_of(&self, number: u32) -> Result<usize, Problem> {
        let place = self.items.iter().position(|resource| resource.number == number);
        place.ok_or_else(|| Problem::bad(format!("The drawing has no resource with the number {number}.")))
    }

    /// The names in their order, as the joined row holds them.
    pub(super) fn joined(&self) -> String {
        joined(self.items.iter().map(|resource| resource.name.as_str()).chain(self.rest.iter().map(String::as_str)))
    }

    /// The number the drawing keeps for the next resource.
    pub(super) fn counter(&self) -> u32 {
        self.numbers.counter()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/resources/list/tests.rs"]
mod tests;
