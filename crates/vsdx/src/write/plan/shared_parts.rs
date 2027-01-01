//! A part that two rows of the masters index name, and what a save may change of it: a master that is edited gets a part of its own, and the pages that use it name that part.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use diacraft_doc::{Master, Page};
use diacraft_opc::name::{fold, resolve};

use crate::limits::Limits;
use crate::ns::{VIS, rel_type};
use crate::read::use_calls::named_by_page;
use crate::test_support::caps;
use crate::write::trees::par::tree_bytes;
use crate::write::trees::parts::{IdWalk, RelRow, RelsTree, folder_of, relative_target, rels_name};
use crate::write::{NameWalk, Plan, R, WriteError};

use super::matched::Matched;
use super::{CT_MASTER, masters_used};

/// The masters of the baseline whose parts more than one row names.
pub(super) struct SharedMasters {
    /// For each shared part, by folded name: the row that keeps it when the edit changes it, which is the first edited one. `None` while a row that is not edited keeps it.
    keepers: HashMap<String, Option<usize>>,
    /// How many of the masters that stay name each relationship of the index.
    named: HashMap<String, usize>,
    /// The places of the masters that a lookup by `ID` finds, which are the first of each `ID`: two masters of a damaged file may have one.
    found: HashSet<usize>,
    /// The walk up the names of the parts made.
    names: NameWalk,
    /// The walk up the free ids of the index's relationships, from the first that is asked for.
    ids: Option<IdWalk>,
    /// The relationships of the index that lead to another part from now on, and the rows that say where.
    left: HashSet<String>,
    given: Vec<RelRow>,
    /// The relationship that each master which shared one with a master that stays names now, by the master's place in the baseline.
    pub(super) moved: HashMap<usize, String>,
    /// The bytes that the copies of parts may still take.
    room: u64,
}

impl SharedMasters {
    /// Takes `bytes` from the room for copies, before they are made.
    fn take_room(&mut self, bytes: usize) -> R<()> {
        const PAST: WriteError = WriteError::Limit("the masters of this file share one part, and each would need its own");
        self.room = u64::try_from(bytes).ok().and_then(|bytes| self.room.checked_sub(bytes)).ok_or(PAST)?;
        Ok(())
    }

    /// The relationship of the index, whose rows are `index`, that the master at `i` names for a part of its own: `rel_id`, the one it has, unless another master that stays names it too, and then
    /// a new one.
    fn relationship_of(&mut self, i: usize, rel_id: &str, index: &RelsTree) -> R<String> {
        let Some(masters) = self.named.get_mut(rel_id).filter(|masters| **masters > 1) else {
            self.left.insert(rel_id.to_owned());
            return Ok(rel_id.to_owned());
        };
        *masters = masters.saturating_sub(1);
        let ids = self.ids.get_or_insert_with(|| index.id_walk());
        let id = ids.next().ok_or(WriteError::Limit("no relationship id was left for a master"))?;
        self.moved.insert(i, id.clone());
        Ok(id)
    }
}

impl Plan<'_> {
    /// The shared parts of the masters of `masters`, found in one pass over the rows.
    pub(super) fn shared_masters(&self, masters: &Matched<'_, Master>) -> SharedMasters {
        let mut rows: HashMap<String, usize> = HashMap::new();
        for part in self.base_master_parts.iter().flatten() {
            *rows.entry(fold(part)).or_default() += 1;
        }
        let mut keepers: HashMap<String, Option<usize>> = HashMap::new();
        for (new, place) in masters.now.iter().zip(&masters.places) {
            let Some((i, old, part)) = place.and_then(|i| Some((i, masters.base.get(i)?, self.base_master_parts.get(i)?.as_ref()?))) else {
                continue;
            };
            let key = fold(part);
            if rows.get(&key).is_none_or(|n| *n < 2) {
                continue;
            }
            let keeper = keepers.entry(key).or_insert(Some(i));
            *keeper = if old.shapes == new.shapes && old.connects == new.connects { None } else { keeper.map(|k| k.min(i)) };
        }
        let mut named: HashMap<String, usize> = HashMap::new();
        for rel_id in masters.places.iter().flatten().filter_map(|i| masters.base.get(*i)?.rel_id.as_deref()) {
            *named.entry(rel_id.to_owned()).or_default() += 1;
        }
        let mut seen: HashSet<u32> = HashSet::new();
        let found = masters.now.iter().zip(&masters.places).filter(|(new, _)| seen.insert(new.id)).filter_map(|(_, place)| *place).collect();
        SharedMasters {
            keepers,
            named,
            found,
            names: NameWalk::new(self.masters_index.as_deref().map_or("/", folder_of), "master", ".xml"),
            ids: None,
            left: HashSet::new(),
            given: Vec::new(),
            moved: HashMap::new(),
            room: caps::copied_bytes(Limits::default().opc.max_package_bytes),
        }
    }

    /// The part the master at `i` of the baseline is patched in: `part`, the one it names, unless a row that keeps that part names it too. Then the master gets a copy of
    /// it with the copy's own relationships, and a relationship in the masters index to the copy (`relate_index_to_split_masters`).
    pub(super) fn part_of_its_own(&mut self, i: usize, old: &Master, part: String, shared: &mut SharedMasters) -> R<String> {
        if shared.keepers.get(&fold(&part)).is_none_or(|keeper| *keeper == Some(i)) {
            return Ok(part);
        }
        let index = self.masters_index.clone().ok_or(WriteError::Mismatch("the masters part is not in the file"))?;
        let rel_id = old.rel_id.as_deref().ok_or(WriteError::Mismatch("a master has a part and no relationship"))?;
        let name = self.next_name(&mut shared.names).ok_or(WriteError::Limit("no part name was left for a master"))?;
        // The relationships of a copy are held as a tree until the file is made.
        let rels = self.bytes_of(&rels_name(&part)).map_or(0, |rels| tree_bytes(rels.len()));
        let bytes = self.bytes_of(&part).ok_or(WriteError::Mismatch("a master part is not in the file"))?;
        shared.take_room(bytes.len().saturating_add(rels))?;
        let bytes = bytes.to_vec();
        self.set_part(&name, bytes, Some(CT_MASTER));
        if self.alive(&rels_name(&part)) {
            let rows = self.rels_mut(&part)?.rows();
            let tree = self.rels_mut(&name)?;
            for row in rows {
                let target = if row.external { None } else { resolve(&part, &row.target).map(|t| relative_target(&name, &t)) };
                tree.add_row(&RelRow { target: target.unwrap_or_else(|| row.target.clone()), ..row });
            }
        }
        let id = shared.relationship_of(i, rel_id, self.rels_mut(&index)?)?;
        shared.given.push(RelRow { id, ty: rel_type(VIS, "master"), target: relative_target(&index, &name), external: false });
        // The pages name a master by its `ID`, which finds the first that has it.
        if shared.found.contains(&i) {
            self.master_part.insert(old.id, name.clone());
            self.split_masters.insert(old.id, part);
        }
        self.edited = true;
        Ok(name)
    }

    /// The relationships of the masters index to the parts that the masters of `shared` were given, in one pass over the index's.
    pub(super) fn relate_index_to_split_masters(&mut self, shared: &SharedMasters) -> R<()> {
        let Some(index) = self.masters_index.clone().filter(|_| !shared.given.is_empty()) else { return Ok(()) };
        let rels = self.rels_mut(&index)?;
        rels.remove_first(&shared.left.iter().map(String::as_str).collect());
        for row in &shared.given {
            rels.add_row(row);
        }
        Ok(())
    }

    /// The pages that use a master that got a part of its own name that part, and let go of the part it shared when no master they use is on it any more.
    pub(super) fn relate_pages_to_split_masters(&mut self) -> R<()> {
        if self.split_masters.is_empty() {
            return Ok(());
        }
        let (base, doc) = (self.base, self.doc);
        let before: HashMap<u32, &Page> = base.pages.iter().map(|p| (p.id, &**p)).collect();
        // The masters the pages of each part use now, and used before.
        let mut parts: BTreeMap<String, (BTreeSet<u32>, BTreeSet<u32>)> = BTreeMap::new();
        for page in doc.pages.iter() {
            let Some(part) = self.page_part.get(&page.id) else { continue };
            let (now, used_before) = parts.entry(part.clone()).or_default();
            now.extend(masters_used(&page.shapes));
            now.extend(named_by_page(doc, page));
            used_before.extend(before.get(&page.id).into_iter().flat_map(|old| masters_used(&old.shapes)));
        }
        for (part, (now, used_before)) in parts {
            self.relate_page(&part, &now, &used_before)?;
        }
        Ok(())
    }

    /// The relationships of the page part `part` to the split masters it uses `now`, and to the parts they left that it used `before`.
    fn relate_page(&mut self, part: &str, now: &BTreeSet<u32>, before: &BTreeSet<u32>) -> R<()> {
        let kept: HashSet<String> = now.iter().filter_map(|id| self.master_part.get(id)).map(|p| fold(p)).collect();
        let wanted: Vec<String> =
            now.iter().filter(|id| self.split_masters.contains_key(id)).filter_map(|id| self.master_part.get(id).cloned()).collect();
        let left: HashSet<String> =
            now.iter().chain(before).filter_map(|id| self.split_masters.get(id)).map(|p| fold(p)).filter(|p| !kept.contains(p)).collect();
        if wanted.is_empty() && left.is_empty() {
            return Ok(());
        }
        let ty = rel_type(VIS, "master");
        let tree = self.rels_mut(part)?;
        let mut named: HashSet<String> = HashSet::new();
        let mut gone: Vec<String> = Vec::new();
        for row in tree.rows().into_iter().filter(|r| r.ty == ty && !r.external) {
            let Some(target) = resolve(part, &row.target).map(|t| fold(&t)) else { continue };
            if left.contains(&target) {
                gone.push(row.id);
            } else {
                named.insert(target);
            }
        }
        tree.remove_ids(&gone.iter().map(String::as_str).collect());
        for target in wanted {
            if named.insert(fold(&target)) {
                let id = tree.next_id();
                tree.add(&id, &ty, &relative_target(part, &target));
            }
        }
        Ok(())
    }
}
