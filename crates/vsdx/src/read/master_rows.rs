//! What is done with a row of the masters index once the part it leads to is known: the one thing in which a whole read, an open that reads no master and a check of every master differ.

use std::sync::Arc;

use diacraft_doc::Master;
use diacraft_sheetxml::price::arc_str;

use crate::error::VsdxError;
use crate::read::held::Derived;
use crate::read::reader::{Parsed, Reader};

/// What is done with a row of the masters index once the part it leads to is known.
pub(crate) trait MasterRows {
    /// The master of the document's list for the row `master`, whose part, if it leads to one, is `part`. `derived` takes the relationship when a field of the master says the whole of it.
    fn row(&mut self, reader: &mut Reader<'_>, master: Master, part: Option<RowPart>, derived: &mut Derived) -> Result<Arc<Master>, VsdxError>;
}

/// Every master is read where its row is, and is the document's.
pub(crate) struct WholeRows;

/// The part a row of the masters index leads to, and whether the row says no more than the master's own fields do (`Reader::row_part`).
pub(crate) type RowPart = (String, bool);

impl Reader<'_> {
    /// Reads the part of `master`, the row of the index, into it: its shapes, its connects and what its root keeps. → what the part gave, or `None` for a master with no readable part.
    pub(crate) fn fill_master(&mut self, master: &mut Master, part: Option<&RowPart>, derived: &mut Derived) -> Result<Option<Parsed>, VsdxError> {
        let Some((target, whole)) = part else { return Ok(None) };
        let Some(parsed) = self.parse_content_part(target, true, master.id)? else { return Ok(None) };
        // The part was read as this master's: its name is the master's, and the row is the master's too when it says no more than the master's fields do.
        self.take_bytes(arc_str(target.len()))?;
        master.part_name = Some(Arc::from(target.as_str()));
        if *whole && let Some(id) = master.rel_id.clone() {
            self.staying(|reader| reader.derive(derived, &id))?;
        }
        master.shapes = parsed.shapes.clone();
        master.connects = parsed.connects.clone();
        self.attach_rest(&mut master.ext, &parsed.ext)?;
        let stats = &mut self.notes.report.stats;
        stats.max_shapes_in_a_master = stats.max_shapes_in_a_master.max(parsed.shape_count.saturating_sub(parsed.markers));
        Ok(Some(parsed))
    }
}

impl MasterRows for WholeRows {
    fn row(&mut self, reader: &mut Reader<'_>, mut master: Master, part: Option<RowPart>, derived: &mut Derived) -> Result<Arc<Master>, VsdxError> {
        let parsed = reader.fill_master(&mut master, part.as_ref(), derived)?;
        reader.masters_parsed.push(parsed);
        Ok(Arc::new(master))
    }
}
