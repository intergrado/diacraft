//! The root elements that the details name, each of which the file has once.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node};

use crate::limits::KEEP_LIMITS;
use crate::model::{NamedRoot, Of, Part, Root, RootRef, measure};
use crate::write::model::{File, Key};

/// Most root elements with one id that a further one is compared with. Those of an opened file have ids of their own, and a drawing holds equal ones once.
const MOST_ALIKE: usize = 16;

/// How often the root elements are compared: two that name others are equal only when those are, and none leads further than this many.
const ROUNDS: usize = 4;

struct Ones<'a> {
    all: Vec<Option<usize>>,
    /// The id of each, and whether it is small enough to be compared.
    ids: Vec<(&'a str, bool)>,
}

impl<'a> Ones<'a> {
    fn of(file: &'a File) -> Ones<'a> {
        let messages: HashSet<Key> = file.messages.iter().map(|message| message.key).collect();
        let shown: HashSet<&str> = file.kept.iter().filter(|(key, _)| messages.contains(key)).map(|(_, id)| id.as_ref()).collect();
        let (mut all, mut ids) = (Vec::with_capacity(file.roots.len()), Vec::with_capacity(file.roots.len()));
        for (at, root) in file.roots.iter().enumerate() {
            let found = element_of(root).map(|(_, _, node, el)| (el, el.attr("id").unwrap_or_default(), measure(node, &KEEP_LIMITS).is_ok()));
            all.push(found.filter(|(el, id, _)| !(el.is("message") && shown.contains(id))).map(|_| at));
            ids.push(found.map(|(_, id, is_small)| (id, is_small && !id.is_empty())).unwrap_or_default());
        }
        Ones { all, ids }
    }

    /// Lets each that stands for itself stand for a later one that says the same. → whether there was one.
    fn join(&mut self, file: &File) -> bool {
        let mut firsts: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut joined: HashMap<usize, usize> = HashMap::new();
        for (at, (id, can_be_compared)) in self.ids.iter().enumerate() {
            if !can_be_compared || self.all.get(at) != Some(&Some(at)) {
                continue;
            }
            let alike = firsts.entry(id).or_default();
            if let Some(first) = alike.iter().take(MOST_ALIKE).find(|first| self.is_same(file, **first, at)) {
                joined.insert(at, *first);
            } else {
                alike.push(at);
            }
        }
        for one in self.all.iter_mut().flatten() {
            *one = joined.get(one).copied().unwrap_or(*one);
        }
        !joined.is_empty()
    }

    fn is_same(&self, file: &File, one: usize, other: usize) -> bool {
        let (Some(one), Some(other)) = (file.roots.get(one), file.roots.get(other)) else { return false };
        let (Some((part, ..)), Some((other_part, ..))) = (element_of(one), element_of(other)) else { return false };
        self.names(one) == self.names(other) && part.says_the_same_as(other_part)
    }

    /// What `root` names, in an order that is no file's.
    fn names<'r>(&self, root: &'r Root) -> Vec<(&'r str, Option<usize>)> {
        let lead = |named: &'r NamedRoot| (named.id.as_ref(), place_of(named).and_then(|place| self.all.get(place).copied().flatten()));
        let mut names: Vec<(&str, Option<usize>)> = root.settings.names.iter().map(lead).collect();
        names.sort_unstable();
        names.dedup();
        names
    }
}

/// The part of `root` that holds its element, that element, and which of the children of `details` it is. `None` when there is none, or more than one.
pub(super) fn element_of(root: &Root) -> Option<(&Part, usize, &Node, &El)> {
    let [part] = root.settings.parts.as_slice() else { return None };
    let children = &part.details.as_ref().filter(|_| part.of == Of::Root)?.children;
    let mut found =
        children.iter().enumerate().filter_map(|(number, node)| if let Node::El(el) = node { Some((part, number, node, el)) } else { None });
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// The root element that `named` leads to, by its place in the file.
pub(super) fn place_of(named: &NamedRoot) -> Option<usize> {
    if let RootRef::Place(place) = named.root { Some(place) } else { None }
}

/// For each root element of `file` the one that stands for it: itself, or an earlier one with the same id that says the same. `None` for one that is not written, because the drawing gives a
/// message with its id, or because it is no element.
pub(in crate::write) fn ones(file: &File) -> Vec<Option<usize>> {
    let mut ones = Ones::of(file);
    for _ in 0..ROUNDS {
        if !ones.join(file) {
            break;
        }
    }
    ones.all
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/details/roots/tests.rs"]
mod tests;
