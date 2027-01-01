//! The connections that a drawing's own formulas glue, worked out once the whole drawing is read.

use diacraft_doc::Document;

use super::{Reader, cost};
use crate::error::OdgError;
use crate::index::PageRead;

impl Reader<'_> {
    /// **The connections DiaCraft's own cells glue by formula**: a drawing DiaCraft saved from a VSDX file keeps a shape's glue
    /// formulas in its own data, and the connection an end of a connector makes is written as the file's glue (and read back as a record of the file's); a pin glued by `LOCTOPAR` has
    /// no ODF glue, so the open works it out again from the formulas, as a VSDX or a `.diacraft` open does ([`diacraft_doc::formula_glue`]). A file no DiaCraft wrote holds no such
    /// formula and gets no record. Each record is charged as a `Connect` row the file holds is, before it is kept, and a page's records are charged before the next page's are made: a page makes no
    /// more of them than the items left pay for and one.
    pub(super) fn derive_glue(&mut self, doc: &mut Document) -> Result<(), OdgError> {
        let res = diacraft_doc::Resolver::new(doc);
        let mut found = Vec::new();
        for (at, page) in doc.pages.iter().enumerate() {
            // One record more than the items left pay for is enough for the charge below to refuse by.
            let most = (self.items_left / cost::CONNECT).saturating_add(1);
            let records = diacraft_doc::formula_glue::derive_page_within(&res, page, most);
            self.report.work.glue_records = self.report.work.glue_records.saturating_add(records.len() as u64);
            let items = records.len().saturating_mul(cost::CONNECT);
            self.take_items(items)?;
            if let Some(entry) = self.report.index.pages_mut().get_mut(at) {
                entry.read_mut().add(PageRead { items: items as u64, ..PageRead::default() });
            }
            if !records.is_empty() || page.connects.has_derived() {
                found.push((at, records));
            }
        }
        diacraft_doc::formula_glue::put_derived(doc, found);
        Ok(())
    }
}
