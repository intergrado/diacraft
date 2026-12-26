//! The items of DiaCraft's solution part that ride in a master, kept for when the master is read.
//!
//! A whole read judges every item once the document is read (`carry/read.rs`). Where masters are read one at a time, **an item of a master is judged with the master**, against the same shapes and
//! with the same answer: an open keeps the items of each master, and [`Reader::carry_of_document`] judges what is left. An item whose master the file does not have, or has twice, is no master's
//! and stays with the rest.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::standin::StandIns;
use diacraft_doc::{Document, Master};
use diacraft_opc::xml::El;
use diacraft_opc::{Rel, Rels};

use crate::carry::{BLOB_REL_TYPE, Item, Kind, is_blob_target, item_of};
use crate::read::reader::Reader;
use crate::read::unheld::tree_bytes;

/// The items of one master, and the relationships of the solution part that they name.
#[derive(Default)]
struct Mine {
    items: Vec<(Kind, El)>,
    rels: Rels,
}

/// The items of DiaCraft's solution part that ride in a master, by the `ID` of the master.
#[derive(Default)]
pub(crate) struct Carried(HashMap<u32, Mine>);

/// Which items of DiaCraft's solution part a read judges when it reads the part.
#[derive(Default)]
pub(crate) enum Apart {
    /// Every one: a whole read, which has its masters.
    #[default]
    No,
    /// An open: those of the document and of its styles. Those of the masters are kept here, and the rest sit beside what an open does not read.
    Open(Carried),
    /// A check: all but those of the masters, which were judged with them.
    Check,
}

impl Reader<'_> {
    /// Judges the items `items` of DiaCraft's solution part that this read is to judge with the document `doc`, which is read. `rels` are the relationships of the part.
    pub(crate) fn carry_of_document(&mut self, doc: &mut Document, items: &[Item<'_>], rels: &Rels) {
        // The caches of the pages and masters the reader parsed hold the lists of their shapes: they are not needed again, and a list another holder shares is copied when an item
        // puts data on a shape of it.
        for parsed in self.parsed.values_mut().flatten().chain(self.masters_parsed.iter_mut().flatten()) {
            parsed.shapes = diacraft_doc::ShapeList::new();
            parsed.connects = diacraft_doc::Connects::new();
        }
        if matches!(self.apart, Apart::No) {
            return self.carry_items(doc, items, rels);
        }
        let mut uses: HashMap<u32, u32> = HashMap::with_capacity(doc.masters.len());
        for master in &doc.masters {
            *uses.entry(master.id).or_insert(0) += 1;
        }
        let (of_masters, rest): (Vec<Item<'_>>, Vec<Item<'_>>) =
            items.iter().partition(|item| master_of(item).is_some_and(|id| uses.get(&id) == Some(&1)));
        match self.apart {
            Apart::Open(_) => {
                self.apart = Apart::Open(self.keep_items(&of_masters, rels));
                let own: Vec<Item<'_>> = rest.into_iter().filter(|item| matches!(item.kind, Kind::Document | Kind::Parts | Kind::Style)).collect();
                self.carry_items(doc, &own, rels);
            }
            _ => self.carry_items(doc, &rest, rels),
        }
    }

    /// A copy of the items of the masters, by master, charged before it is made. Where the memory is spent none is kept, and the report says so.
    fn keep_items(&mut self, items: &[Item<'_>], rels: &Rels) -> Carried {
        let size = items.iter().fold(0u64, |sum, item| sum.saturating_add(tree_bytes(item.wrapper)));
        if self.take_exact(size).is_err() {
            self.notes.warn("diacraft_items_not_read", || {
                "the memory a read may hold is spent: the items of DiaCraft's part that ride in masters are left out".to_owned()
            });
            return Carried::default();
        }
        let by_id: HashMap<&str, &Rel> = rels
            .items
            .iter()
            .filter(|row| row.ty == BLOB_REL_TYPE && row.target.as_deref().is_some_and(is_blob_target))
            .map(|row| (row.id.as_str(), row))
            .collect();
        let mut of: HashMap<u32, Mine> = HashMap::new();
        for item in items {
            let Some(id) = master_of(item) else { continue };
            let mine = of.entry(id).or_default();
            mine.items.push((item.kind, item.wrapper.clone()));
            // A master's items name a part of DiaCraft's only for the original of a picture.
            mine.rels.items.extend(item.fragment.attr("path").and_then(|path| by_id.get(path)).map(|&row| row.clone()));
        }
        Carried(of)
    }

    /// Judges the items that `carried` has for `master`, which is read. → the master with what rides in it, and the PNGs that stand for the pictures put in it.
    pub(crate) fn carry_master(&mut self, master: Master, carried: &Carried) -> (Arc<Master>, StandIns) {
        let id = master.id;
        let master = Arc::new(master);
        let Some(mine) = carried.0.get(&id) else { return (master, StandIns::default()) };
        let items: Vec<Item<'_>> = mine.items.iter().filter_map(|(kind, wrapper)| item_of(*kind, wrapper)).collect();
        let mut one = Document::empty();
        one.masters.push(Arc::clone(&master));
        drop(master);
        self.carry_items(&mut one, &items, &mine.rels);
        let read = one.masters.get(0).cloned().unwrap_or_default();
        (read, one.stand_ins)
    }
}

/// The `ID` of the master that `item` rides in; `None` for an item of anything else, and for one whose master cannot be read.
fn master_of(item: &Item<'_>) -> Option<u32> {
    let key = match item.kind {
        Kind::Master => "id",
        Kind::MasterShape | Kind::MasterPicture => "of",
        _ => return None,
    };
    item.wrapper.attr(key).and_then(|value| value.parse().ok())
}
