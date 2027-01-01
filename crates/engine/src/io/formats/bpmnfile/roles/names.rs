//! The names of the resources in the drawing's list. Two that differ in letter case alone are one resource, unless the simulation of the file tells them apart.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::MOST_CHARS;

/// The names of the list so far, all in small letters.
#[derive(Default)]
pub(super) struct Names {
    /// The place of each in the list.
    places: HashMap<String, usize>,
    /// The names that the file has. None of them is made of another one and a number.
    given: HashSet<String>,
    /// For each name that is repeated the last number that stands after it.
    last: HashMap<String, u32>,
}

impl Names {
    /// No name yet, in the list of a file whose resources have the names `given`.
    pub(super) fn beside<'a>(given: impl Iterator<Item = &'a str>) -> Names {
        Names { given: given.map(str::to_lowercase).collect(), ..Names::default() }
    }

    /// The place of the resource `name`: that of an earlier one with its name, else `next`, where the list has room for one more. One that is `apart` gets a place of its own in any case,
    /// with a number after a name that is there. → the place, and the name when it is a new one.
    pub(super) fn place(&mut self, name: Arc<str>, apart: bool, next: Option<usize>) -> Option<(usize, Option<Arc<str>>)> {
        let lower = name.to_lowercase();
        let known = self.places.get(&lower).copied();
        if let Some(place) = known.filter(|_| !apart) {
            return Some((place, None));
        }
        let next = next?;
        if known.is_none() {
            self.places.insert(lower, next);
            return Some((next, Some(name)));
        }
        let number = self.last.entry(lower).or_insert(1);
        loop {
            *number = number.saturating_add(1);
            let end = format!(" {number}");
            let start: String = name.chars().take(MOST_CHARS.saturating_sub(end.len())).collect();
            let numbered = format!("{}{end}", start.trim_end());
            let lower = numbered.to_lowercase();
            if !self.given.contains(&lower) && !self.places.contains_key(&lower) {
                self.places.insert(lower, next);
                return Some((next, Some(Arc::from(numbered))));
            }
        }
    }
}
