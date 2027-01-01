//! The ids that the details keep, in the order in which they are given.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node};

use super::inner::{is_of_model, with_ids};
use super::plan::has_row;
use super::roots::{element_of, place_of};
use crate::limits::KEEP_LIMITS;
use crate::model::{Measure, NamedRoot, measure};
use crate::names::declared;
use crate::schema::is_role;
use crate::write::first_holder;
use crate::write::ids::{MOST_CHARS, is_id};
use crate::write::model::{File, Key};
use crate::write::part::{Part, Place};
use crate::write::settings::Holders;

/// The attributes that may name a type, a process or an address without a prefix, and that may name nothing.
const OPEN: [&str; 6] = ["calledElement", "definition", "evaluatesToTypeRef", "implementationRef", "structureRef", "type"];

/// An id that a detail has in the opened file.
pub(in crate::write) struct Claim<'a> {
    /// The key whose element has it, or in whose details it stands. It says who comes first.
    pub(in crate::write) key: Key,
    pub(in crate::write) at: Place,
    /// Which child of `details` it stands in. `None` for the id of the element at `at` itself.
    pub(in crate::write) child: Option<usize>,
    pub(in crate::write) id: &'a str,
}

/// The ids that the details of a file keep.
#[derive(Default)]
pub(in crate::write) struct Claims<'a> {
    /// In the order of their keys, and for one key that of the element itself first, then those in its details and then those of the root elements that it is the first to name.
    pub(in crate::write) all: Vec<Claim<'a>>,
    /// The words of open references, which nothing that is made may be called by chance.
    pub(in crate::write) words: Vec<&'a str>,
    /// The role elements among the details of the elements themselves, each with the child of them that it is, in the order of their files.
    pub(in crate::write) roles: Vec<(Place, usize, &'a El)>,
    /// What was read of each `details`, however many shapes hold it.
    read: HashMap<*const El, Read<'a>>,
    /// How much of the details was looked into.
    looked: Measure,
    is_full: bool,
}

/// The ids in one `details`: that of the element itself, and those in each child that is small enough for a file, with its number and its size.
struct Read<'a> {
    id: Option<&'a str>,
    children: Vec<(usize, Measure, Vec<&'a str>)>,
    /// The children that are roles.
    roles: HashMap<usize, &'a El>,
}

impl<'a> Claims<'a> {
    /// Those of what `holders` have in `file`. `ones` says which root element stands for each.
    pub(in crate::write) fn of(file: &'a File, holders: &Holders<'a>, ones: &[Option<usize>]) -> Claims<'a> {
        let mut claims = Claims::default();
        for (at, details) in holders.first_details() {
            claims.add(at.0, at, details);
        }
        claims.roots(file, holders, ones);
        claims.all.sort_by(|one, other| first_holder(one.key, other.key));
        claims
    }

    /// Adds the ids in `details`, those of the element at `at`, which count as `key`'s.
    fn add(&mut self, key: Key, at: Place, details: &'a El) {
        if self.is_full {
            return;
        }
        let one = std::ptr::from_ref(details);
        let read = self.read.remove(&one).unwrap_or_else(|| self.first(details));
        self.all.extend(read.id.filter(|_| !has_row(at)).map(|id| Claim { key, at, child: None, id }));
        for (number, size, ids) in &read.children {
            let Some(looked) = self.looked.with(*size, &KEEP_LIMITS) else {
                // No file has room for what comes after it.
                self.is_full = true;
                break;
            };
            self.looked = looked;
            self.all.extend(ids.iter().map(|id| Claim { key, at, child: Some(*number), id }));
            self.roles.extend(read.roles.get(number).map(|el| (at, *number, *el)));
        }
        self.read.insert(one, read);
    }

    /// Reads `details`, which no holder before had.
    fn first(&mut self, details: &'a El) -> Read<'a> {
        self.attributes(details);
        let id = details.attr("id").filter(|id| is_id(id, MOST_CHARS));
        let roles = details.children.iter().enumerate().filter_map(|(number, node)| match node {
            Node::El(el) if is_role(el.local()) => Some((number, el)),
            _ => None,
        });
        let children = details.children.iter().enumerate().filter_map(|(number, node)| self.child(number, node)).collect();
        Read { id, children, roles: roles.collect() }
    }

    /// The child `node` of a `details`, its number `number` and the ids in it. `None` for one that is no element or too much for a file.
    fn child(&mut self, number: usize, node: &'a Node) -> Option<(usize, Measure, Vec<&'a str>)> {
        let Node::El(el) = node else { return None };
        let size = measure(node, &KEEP_LIMITS).ok()?;
        self.words_in(el);
        let ids = with_ids(el);
        // One id that no file can have, and the detail is in none.
        let are_ids = ids.iter().all(|id| is_id(id, MOST_CHARS));
        Some((number, size, if are_ids { ids } else { Vec::new() }))
    }

    /// Adds the ids of the root element at `at`, the child `node` of its details, which counts as `key`'s.
    fn root(&mut self, key: Key, at: usize, (number, node): (usize, &'a Node)) {
        if self.is_full {
            return;
        }
        let Some((_, size, ids)) = self.child(number, node) else { return };
        let looked = self.looked.with(size, &KEEP_LIMITS);
        self.is_full = looked.is_none();
        if let Some(looked) = looked {
            self.looked = looked;
            self.all.extend(ids.into_iter().map(|id| Claim { key, at: (Key::Definitions, Part::Root(at)), child: Some(number), id }));
        }
    }

    fn words_in(&mut self, el: &'a El) {
        if is_of_model(el) {
            self.attributes(el);
            el.elements().for_each(|child| self.words_in(child));
        }
    }

    fn attributes(&mut self, el: &'a El) {
        let named = el.attrs.iter().filter(|(name, _)| OPEN.contains(&name.as_str()) && declared(name).is_none());
        self.words.extend(named.map(|(_, value)| value.trim()).filter(|word| is_id(word, MOST_CHARS)));
    }

    /// Adds the ids of the root elements, each once, by the first in the order of the holders whose entry leads to it.
    fn roots(&mut self, file: &'a File, holders: &Holders<'a>, ones: &[Option<usize>]) {
        let mut met: HashSet<usize> = HashSet::new();
        let mut read: HashSet<*const [NamedRoot]> = HashSet::new();
        let lead = |named: &NamedRoot| ones.get(place_of(named)?).copied().flatten();
        let named = holders.names().into_iter().filter(|(_, names)| read.insert(std::ptr::from_ref(*names)));
        let named = named.map(|(key, names)| (key, names.iter().rev().filter_map(lead).collect()));
        // Those of the whole drawing that its entry does not name come last.
        let of_document = file.roots.iter().enumerate().filter(|(at, root)| root.is_of_document && ones.get(*at) == Some(&Some(*at)));
        for (key, mut waiting) in named.chain(of_document.map(|(at, _)| (Key::Definitions, vec![at]))) {
            while let Some(at) = waiting.pop() {
                if !met.insert(at) {
                    continue;
                }
                let Some(root) = file.roots.get(at) else { continue };
                if let Some((_, number, node, _)) = element_of(root) {
                    self.root(key, at, (number, node));
                }
                waiting.extend(root.settings.names.iter().rev().filter_map(lead));
            }
        }
    }
}
