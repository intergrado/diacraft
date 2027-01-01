//! Every master read in its turn, shown to a visitor and let go of.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Connects, Document, Master, ShapeList};

use super::Visit;
use super::master_read::master_bytes;
use super::skeleton::Skeleton;
use crate::error::VsdxError;
use crate::read::content_part::content_key;
use crate::read::held::Derived;
use crate::read::master_rows::{MasterRows, RowPart};
use crate::read::reader::Reader;

/// Every master read in its turn, shown to a visitor and let go of.
pub(super) struct CheckedRows<'c, 'v> {
    opened: &'c Skeleton,
    visit: &'c mut Visit<'v>,
    /// How many rows that are still to come lead to each part, by the key the parsed part is remembered under: a part that a later row names is not let go of.
    to_come: HashMap<String, usize>,
    /// The bytes of each master read so far.
    pub sizes: Vec<u64>,
}

impl<'c, 'v> CheckedRows<'c, 'v> {
    pub(super) fn new(opened: &'c Skeleton, visit: &'c mut Visit<'v>) -> CheckedRows<'c, 'v> {
        let mut to_come: HashMap<String, usize> = HashMap::new();
        for (name, _) in opened.parts.iter().flatten() {
            *to_come.entry(content_key(name, true)).or_insert(0) += 1;
        }
        CheckedRows { opened, visit, to_come, sizes: Vec::with_capacity(opened.parts.len()) }
    }

    /// Whether a later row leads to the part `key`, this row being counted as read.
    fn comes_again(&mut self, key: &str) -> bool {
        let Some(left) = self.to_come.get_mut(key) else { return false };
        *left = left.saturating_sub(1);
        *left > 0
    }
}

impl Reader<'_> {
    /// Lets go of the master just read, whose parsed part is remembered as `key`, and gives back what was charged since the budget had `before` bytes spent, but for what outlives the master
    /// ([`Reader::staying`]). That the part was read is remembered: it is no unknown part of the package.
    fn let_go_of_master(&mut self, key: Option<&str>, before: u64) {
        if let Some(Some(parsed)) = key.and_then(|key| self.parsed.get_mut(key)) {
            parsed.shapes = ShapeList::new();
            parsed.connects = Connects::new();
            parsed.ext = Vec::new();
        }
        self.sheets.forget_units();
        self.media.let_go();
        self.originals.let_go();
        let spent = self.sheets.stats().bytes.saturating_sub(before);
        self.sheets.give_bytes(spent.saturating_sub(self.stays));
    }
}

impl MasterRows for CheckedRows<'_, '_> {
    fn row(&mut self, reader: &mut Reader<'_>, master: Master, part: Option<RowPart>, derived: &mut Derived) -> Result<Arc<Master>, VsdxError> {
        let at = self.sizes.len();
        let before = reader.sheets.stats().bytes;
        let rels_before = reader.held.rels.len();
        reader.stays = 0;
        let mut full = master.clone();
        let parsed = reader.fill_master(&mut full, part.as_ref(), derived)?;
        if self.opened.pages
            && let Some(parsed) = &parsed
        {
            // A shape of a page may name a shape of this master, which is not here any more when the pages are read.
            reader.master_shape_ids.insert(at, parsed.shapes.walk().map(|(shape, _)| shape.id).collect());
        }
        reader.masters_parsed.push(None);
        drop(parsed);
        let (full, stand_ins) = reader.carry_master(full, &self.opened.carried);
        // A part of the master that did not inflate ends the check here: what was read of the master is not the file's.
        reader.answer(Ok(()))?;
        let mut one = Document::empty();
        one.masters.push(full);
        one.check_limits().map_err(VsdxError::Model)?;
        if let Some(full) = one.masters.get(0) {
            self.sizes.push(master_bytes(full, &stand_ins, reader.held.rels.get(rels_before..).unwrap_or_default()));
            (self.visit)(&self.opened.doc, at, full);
        }
        drop((one, stand_ins));
        let key = part.map(|(name, _)| content_key(&name, true));
        if !key.as_deref().is_some_and(|key| self.comes_again(key)) {
            reader.let_go_of_master(key.as_deref(), before);
        }
        Ok(Arc::new(master))
    }
}
