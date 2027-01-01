//! The rows of the masters index as an open reads them: noted, and not followed.

use std::sync::Arc;

use diacraft_doc::Master;
use diacraft_sheetxml::price::arc_str;

use crate::error::VsdxError;
use crate::read::held::Derived;
use crate::read::master_rows::{MasterRows, RowPart};
use crate::read::reader::Reader;

/// No master is read: the row is the document's master, and the part it leads to is noted.
#[derive(Default)]
pub(super) struct NotedRows(pub Vec<Option<RowPart>>);

impl MasterRows for NotedRows {
    fn row(&mut self, reader: &mut Reader<'_>, mut master: Master, part: Option<RowPart>, _: &mut Derived) -> Result<Arc<Master>, VsdxError> {
        if let Some((name, _)) = part.as_ref().filter(|(name, _)| reader.has_part(name)) {
            reader.take_bytes(arc_str(name.len()))?;
            master.part_name = Some(Arc::from(name.as_str()));
        }
        self.0.push(part);
        Ok(Arc::new(master))
    }
}
