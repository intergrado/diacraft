//! The names of the shapes of one level, indexed by the ways a formula and a new name find them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Shape, ShapeList};

use super::super::MAX_COMPARED_BYTES;
use crate::draw::change_ids::{self, Move, Standing};

/// The index of one level.
#[derive(Default)]
pub(super) struct NamesOfLevel {
    /// What each place holds, as the maps below hold it.
    shapes: BTreeMap<u32, Held>,
    /// By the name a formula reads a shape by (its `NameU`, else its `Name`).
    read: BTreeMap<Arc<str>, Places>,
    /// The shapes with a name of their own, by that name and their `ID`.
    numbered: BTreeMap<(Arc<str>, u32), Places>,
    /// The shapes with no name of their own, by their master's stem and their `ID`.
    instances: BTreeMap<(Arc<str>, u32), Places>,
    /// The shapes that are not deleted, by each of their names in lower case.
    folded: BTreeMap<String, Places>,
    /// The names the renames of this edit have given, in lower case.
    given: BTreeSet<String>,
    /// The stem of each master looked at.
    stems: BTreeMap<u32, Option<Arc<str>>>,
}

/// The names of one shape.
struct Held {
    id: u32,
    deleted: bool,
    name: Option<Arc<str>>,
    name_u: Option<Arc<str>>,
    /// The stem of the master, for a shape with no name of its own.
    stem: Option<Arc<str>>,
}

/// The places of the shapes a name stands for, lowest first.
type Places = BTreeSet<u32>;

impl NamesOfLevel {
    /// Reads each shape of `list` once.
    pub(super) fn of(doc: &Document, list: &ShapeList) -> NamesOfLevel {
        let mut level = NamesOfLevel::default();
        for at in 0..list.len().min(MAX_SHAPES_PER_PAGE) {
            crate::tally::draw::node_walked();
            let (Some(shape), Ok(place)) = (list.get(at), u32::try_from(at)) else { break };
            level.add(doc, place, shape);
        }
        level
    }

    /// Reads the shape at `place` of `list` again.
    pub(super) fn reread(&mut self, doc: &Document, list: &ShapeList, place: u32) {
        self.remove(place);
        if let Some(shape) = usize::try_from(place).ok().and_then(|at| list.get(at)) {
            self.add(doc, place, shape);
        }
    }

    /// Whether a shape other than the one at `place`, not deleted, holds `name` as its `Name` or its `NameU`, in any case.
    pub(super) fn peer_holds(&self, name: &str, place: u32) -> bool {
        self.folded.get(&name.to_lowercase()).is_some_and(|places| places.iter().any(|at| *at != place))
    }

    pub(super) fn gives(&self, name: &str) -> bool {
        self.given.contains(&name.to_lowercase())
    }

    pub(super) fn give(&mut self, name: &str) {
        self.given.insert(name.to_lowercase());
    }

    /// The `ID` of a shape other than the one at `place` that reads by the whole name `name` as a name, or a master's stem, and an `ID`.
    pub(super) fn captured(&self, name: &str, place: u32) -> Option<u32> {
        let (head, id) = diacraft_calc::name_and_id(name)?;
        let key = (Arc::from(head), id);
        let reads = |places: Option<&Places>| {
            places.is_some_and(|places| places.iter().any(|at| *at != place && self.shapes.get(at).is_some_and(|held| !held.deleted)))
        };
        (reads(self.numbered.get(&key)) || reads(self.instances.get(&key))).then_some(id)
    }

    /// How the shape of `moved`, at `place`, stands among the others: see [`Standing`].
    pub(super) fn standing(&self, moved: &Move, place: u32) -> Standing {
        let other = |places: Option<&Places>| places.and_then(|places| places.iter().copied().find(|at| *at != place));
        match (&moved.name, &moved.stem) {
            (Some(old), _) => {
                let whole: Arc<str> = Arc::from(format!("{old}.{}", moved.was));
                Standing {
                    alone: other(self.read.get(old)).is_none_or(|first| first >= place),
                    whole_held: other(self.read.get(&whole)).is_some(),
                    instance: false,
                }
            }
            (None, Some(stem)) => {
                let whole: Arc<str> = Arc::from(format!("{stem}.{}", moved.was));
                let key = (Arc::clone(stem), moved.was);
                let blocked = other(self.read.get(&whole)).is_some() || other(self.numbered.get(&key)).is_some();
                let first = other(self.instances.get(&key));
                Standing { alone: false, whole_held: false, instance: !blocked && first.is_none_or(|first| first > place) }
            }
            (None, None) => Standing::default(),
        }
    }

    fn add(&mut self, doc: &Document, place: u32, shape: &Shape) {
        let stem = match (&shape.name_u, &shape.name, shape.master) {
            (None, None, Some(master)) => self.stems.entry(master).or_insert_with(|| change_ids::stem_of(doc, shape)).clone(),
            _ => None,
        };
        let held = Held { id: shape.id, deleted: shape.del, name: shape.name.clone(), name_u: shape.name_u.clone(), stem };
        if let Some(name) = held.name_u.as_ref().or(held.name.as_ref()) {
            self.read.entry(Arc::clone(name)).or_default().insert(place);
            self.numbered.entry((Arc::clone(name), held.id)).or_default().insert(place);
        }
        if let Some(stem) = &held.stem {
            self.instances.entry((Arc::clone(stem), held.id)).or_default().insert(place);
        }
        if !held.deleted {
            for name in [&held.name, &held.name_u].into_iter().flatten().filter(|name| name.len() <= MAX_COMPARED_BYTES) {
                self.folded.entry(name.to_lowercase()).or_default().insert(place);
            }
        }
        self.shapes.insert(place, held);
    }

    fn remove(&mut self, place: u32) {
        let Some(held) = self.shapes.remove(&place) else { return };
        if let Some(name) = held.name_u.as_ref().or(held.name.as_ref()) {
            forget(&mut self.read, name, place);
            forget(&mut self.numbered, &(Arc::clone(name), held.id), place);
        }
        if let Some(stem) = &held.stem {
            forget(&mut self.instances, &(Arc::clone(stem), held.id), place);
        }
        for name in [&held.name, &held.name_u].into_iter().flatten().filter(|name| name.len() <= MAX_COMPARED_BYTES) {
            forget(&mut self.folded, &name.to_lowercase(), place);
        }
    }
}

/// Takes `place` out of the places of `key`, and the key with none left out of the map.
fn forget<K: Ord>(map: &mut BTreeMap<K, Places>, key: &K, place: u32) {
    if let Some(places) = map.get_mut(key) {
        places.remove(&place);
        if places.is_empty() {
            map.remove(key);
        }
    }
}
