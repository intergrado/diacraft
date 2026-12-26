//! The patterns of the instances of one page: which instance has which.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{MasterStep, Owner, ShapeRef, SheetRef};

use crate::eval::Evaluator;
use crate::propagate::affected::{Key, MasterCross, master_cross_of};
use crate::recalc::walk_master;
use crate::rules::{INSTANCE_BYTES, KEY_BYTES, READING_BYTES};

use super::Entry;
use super::pattern::{Pattern, PatternReader};
use super::structure::Structure;

/// The patterns of the instances of one page ([`Pattern`]): which instance has which. **An instance costs its place here and no reader**: a page of thousands of instances of one master holds what the
/// members of one read. An instance keeps its pattern for as long as the graph is kept, since a change to its structure makes the graph again (`built.rs`, `same_identity`).
#[derive(Debug, Default)]
pub(super) struct Patterns {
    /// The page the instances are on, which is one for a graph.
    page: Option<Owner>,
    /// Whether a shape of a master reads beyond its sheet, by the master's `ID`: an entry for a master the document holds.
    masters: HashMap<u32, bool>,
    kept: Vec<Kept>,
    by_structure: HashMap<Structure, usize>,
    /// The place in `kept` of the pattern of each instance, by the instance's path on the page.
    of: HashMap<Arc<[u32]>, usize>,
    /// The places in `kept` of the patterns that read a cell of the page's sheet or the document's, by the cell.
    outside: HashMap<Key, Vec<usize>>,
}

/// A pattern and the paths of the instances that have it.
#[derive(Debug)]
struct Kept {
    pattern: Pattern,
    instances: Vec<Arc<[u32]>>,
}

impl Patterns {
    /// The pattern of the instance that `step` names, found when first asked: the structure of the instance is looked at, and the pattern is made for the first instance of its structure. What is
    /// charged for it is added to `bytes`. `None` for an instance of a master that reads nothing beyond its sheets, which costs nothing here, and when the budget ran out.
    pub(super) fn of(&mut self, ev: &mut Evaluator<'_, '_>, step: &MasterStep, memo: &mut MasterCross, bytes: &mut u64) -> Option<&Pattern> {
        let instance = &step.instance;
        if !self.reads_beyond(ev, step.master, memo) {
            return None;
        }
        let at = match self.of.get(instance.path.as_slice()) {
            Some(known) => *known,
            None => {
                let structure = Structure::of(ev, instance)?;
                let at = match self.by_structure.get(&structure) {
                    Some(known) => *known,
                    None => self.make(ev, instance, structure, memo, bytes)?,
                };
                let place = place_bytes(&instance.path);
                if !ev.ctx.hold_bytes(place) {
                    return None;
                }
                *bytes = bytes.saturating_add(place);
                self.page = Some(instance.owner);
                let path: Arc<[u32]> = Arc::from(instance.path.as_slice());
                self.kept.get_mut(at)?.instances.push(Arc::clone(&path));
                self.of.insert(path, at);
                at
            }
        };
        self.kept.get(at).map(|kept| &kept.pattern)
    }

    /// Whether a shape of the master `id` holds a formula that reads beyond its sheet: looked at once for the master.
    fn reads_beyond(&mut self, ev: &mut Evaluator<'_, '_>, id: u32, memo: &mut MasterCross) -> bool {
        if let Some(known) = self.masters.get(&id) {
            return *known;
        }
        let mut reads = false;
        if let Some(master) = ev.res.master(id) {
            walk_master(master, &mut |sheet, _| {
                if let SheetRef::Shape(at) = sheet
                    && !reads
                {
                    reads = !master_cross_of(ev, memo, at).is_empty();
                }
            });
        }
        self.masters.insert(id, reads);
        reads
    }

    /// Makes the pattern of `structure`. → its place in `kept`.
    fn make(
        &mut self,
        ev: &mut Evaluator<'_, '_>,
        instance: &ShapeRef,
        structure: Structure,
        memo: &mut MasterCross,
        bytes: &mut u64,
    ) -> Option<usize> {
        let shapes = KEY_BYTES.saturating_mul(u64::try_from(structure.len()).unwrap_or(u64::MAX));
        if !ev.ctx.hold_bytes(shapes) {
            return None;
        }
        let pattern = Pattern::make(ev, instance, &structure, memo)?;
        *bytes = bytes.saturating_add(shapes).saturating_add(pattern.bytes);
        let at = self.kept.len();
        for key in pattern.read_outside() {
            self.outside.entry(key.clone()).or_default().push(at);
        }
        self.kept.push(Kept { pattern, instances: Vec::new() });
        self.by_structure.insert(structure, at);
        Some(at)
    }

    /// Calls `f` with the paths of the instances in which the patterns hold readers of the cell `key`, and with those readers, once for a pattern and the instances that have it.
    fn each<'a>(&'a self, key: &Key, mut f: impl FnMut(&'a [Arc<[u32]>], &'a [PatternReader])) {
        let (sheet, place) = key;
        match sheet {
            // The cell may be read in each instance its shape is in: a member of an instance may be an instance itself. A shape of a master is in none.
            SheetRef::Shape(at) if self.page == Some(at.owner) => {
                for cut in 1..=at.path.len() {
                    let Some((above, below)) = at.path.split_at_checked(cut) else { continue };
                    if let Some((instance, n)) = self.of.get_key_value(above)
                        && let Some(kept) = self.kept.get(*n)
                    {
                        f(std::slice::from_ref(instance), kept.pattern.readers_within(below, place));
                    }
                }
            }
            SheetRef::Page(_) | SheetRef::Document => {
                for kept in self.outside.get(key).into_iter().flatten().filter_map(|n| self.kept.get(*n)) {
                    f(&kept.instances, kept.pattern.readers_outside(key));
                }
            }
            SheetRef::Shape(_) | SheetRef::Style(_) | SheetRef::Master(_) => {}
        }
    }

    /// How many readers [`Patterns::readers`] gives for the cell `key`, and what a list of them is charged: a reading each, and 4 bytes for each number of its path, which may be 200 long. Found from the
    /// instances and the readers of each pattern, and not by a look at each reader in each instance.
    pub(super) fn weight(&self, key: &Key) -> (usize, u64) {
        let (mut count, mut numbers) = (0_usize, 0_usize);
        self.each(key, |instances, readers| {
            let above = instances.iter().fold(0_usize, |sum, path| sum.saturating_add(path.len()));
            let below = readers.iter().fold(0_usize, |sum, reader| sum.saturating_add(reader.path.len()));
            count = count.saturating_add(instances.len().saturating_mul(readers.len()));
            numbers = numbers.saturating_add(above.saturating_mul(readers.len())).saturating_add(below.saturating_mul(instances.len()));
        });
        let long = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        (count, READING_BYTES.saturating_mul(long(count)).saturating_add(long(numbers).saturating_mul(4)))
    }

    /// Adds the readers of the cell `key` that the patterns hold, in every instance that has them, to `out`, in no order.
    pub(super) fn readers(&self, key: &Key, out: &mut Vec<Entry>) {
        let Some(owner) = self.page else { return };
        self.each(key, |instances, readers| {
            for instance in instances {
                out.extend(readers.iter().map(|reader| entry_in(owner, instance, reader)));
            }
        });
    }
}

/// What the instance at `path` is charged.
fn place_bytes(path: &[u32]) -> u64 {
    INSTANCE_BYTES.saturating_add(u64::try_from(path.len()).unwrap_or(u64::MAX).saturating_mul(4))
}

/// The reader `reader` of the instance at `instance`, as an entry of the graph.
fn entry_in(owner: Owner, instance: &[u32], reader: &PatternReader) -> Entry {
    let mut path = Vec::with_capacity(instance.len().saturating_add(reader.path.len()));
    path.extend_from_slice(instance);
    path.extend_from_slice(&reader.path);
    Entry::new(reader.ord, (SheetRef::Shape(ShapeRef { owner, path }), reader.addr.clone()))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/propagate/index/patterns/probes.rs"]
mod probes;
