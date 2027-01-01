//! The ids of a file: the ones the drawing keeps, by its rows and in the technical details, and the ones made for everything else.

mod give;

pub use give::first_holder;
pub(crate) use give::{MOST_CHARS, is_id, made_for};

use std::collections::{HashMap, HashSet};

use super::contents::Contents;
use super::details::{Claims, ones, said_by};
use super::model::{File, Key, Role, Text};
use super::part::{Part, Place};
use super::settings::{Holders, ids_in};

/// The ids of a file. They are given once, before the file is written, so that whoever adds to it can ask for them.
///
/// Every id of the file is among them. The id of the relationship that holds a simulation is for whoever adds it, who asks [`Ids::is_taken`] first.
#[derive(Clone, Debug, Default)]
pub struct Ids {
    given: HashMap<Place, Text>,
    taken: HashSet<Text>,
    replaced: Vec<Key>,
    /// The ids in the details of an element, by the child of them that they stand in, in the order in which that has them.
    inner: HashMap<(Place, usize), Vec<Text>>,
    /// Which root element of the file stands for each. `None` for one that is not written.
    roots: Vec<Option<usize>>,
    /// The last number that was given after an id, so that many alike cost no more than as many that differ.
    numbers: HashMap<String, usize>,
    /// How many ids were tried.
    steps: u64,
}

impl Ids {
    /// Gives an id to everything in `file`. None that is made is one that a setting of another program holds.
    pub fn of(file: &File) -> Ids {
        Ids::beside(file, ids_in(&Holders::of(file, &Contents::of(file)), &file.roots))
    }

    /// Gives an id to everything in `file`, and none of `taken` to what keeps no id.
    pub(super) fn beside<'t>(file: &File, taken: impl IntoIterator<Item = &'t str>) -> Ids {
        let contents = Contents::of(file);
        let mut ids = Ids { roots: ones(file), ..Ids::default() };
        let claims = Claims::of(file, &Holders::of(file, &contents), &ids.roots);
        ids.keep(file, &contents, &claims, taken);
        for (role, at, child) in said_by(file, &contents, &claims) {
            ids.share(role, at, child);
        }
        ids.give_roots(file, &contents);
        contents.met.iter().for_each(|met| ids.give_met(*met, &contents));
        file.pages.iter().for_each(|page| ids.give_diagram(page));
        ids
    }

    /// The id of the element of `key`. `None` for one that is not in the file. For data joined to a sequence flow it is the one that the ids of its two halves are made from.
    pub fn id(&self, key: Key) -> Option<&str> {
        self.part((key, Part::Itself))
    }

    /// The id of the element that says `role` of `activity`.
    pub fn role(&self, activity: Key, role: &Role) -> Option<&str> {
        self.part((activity, Part::Role(*role)))
    }

    /// Whether something in the file has the id `id`.
    pub fn is_taken(&self, id: &str) -> bool {
        self.taken.contains(id)
    }

    /// What was to keep an id and got another one, by page ID and then shape ID.
    pub fn replaced(&self) -> &[Key] {
        &self.replaced
    }

    /// Every id given, with the element it is given to, in no order.
    pub(super) fn all(&self) -> impl Iterator<Item = (Place, &str)> {
        self.given.iter().map(|(place, id)| (*place, id.as_ref()))
    }

    pub(super) fn part(&self, place: Place) -> Option<&str> {
        self.given.get(&place).map(AsRef::as_ref)
    }

    /// The ids in the child with the number `child` of the details of the element at `place`, one for each element in it that has one, itself counted.
    pub(super) fn inner(&self, place: Place, child: usize) -> &[Text] {
        self.inner.get(&(place, child)).map(Vec::as_slice).unwrap_or_default()
    }

    /// The root element that stands for the one at `place` among those of the file. `None` when that is not written.
    pub(super) fn root(&self, place: usize) -> Option<usize> {
        self.roots.get(place).copied().flatten()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/write/ids/tests.rs"]
mod tests;
