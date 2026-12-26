//! A `Cell` directly under a sheet: put in the sheet, with a note of its place when a section stands before it.

use std::mem::size_of;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{ExtData, Kept, RawAttrs, Sheet};

use super::{Cx, SheetReader, SheetTally, Took};
use crate::limits::LimitError;
use crate::model::cost::{chunk, push_bytes};
use crate::sheet::cell_places;
use crate::sheet::diag::Diagnostics;
use crate::sheet::price;

impl SheetReader {
    /// Puts the `Cell` element `el` in `sheet`, or keeps it whole when it cannot go there ([`SheetReader::put_cell`]), and notes a cell that stands after a section ([`cell_places`]).
    pub(super) fn sheet_cell<D: Diagnostics>(
        &mut self,
        cx: &mut Cx<'_, D>,
        sheet: &mut Sheet,
        tally: &mut SheetTally,
        el: &El,
        typed: usize,
    ) -> Result<Took, LimitError> {
        let (cells, passthrough) = (&mut sheet.cells, &mut sheet.passthrough);
        if !self.put_cell(cx, cells, &mut tally.order, passthrough, typed, el)? {
            return Ok(Took::Kept);
        }
        if !sheet.sections.is_empty()
            && let Some(name) = tally.order.last()
        {
            self.note_place(sheet, name.as_str())?;
        }
        Ok(Took::Typed)
    }

    /// Notes that the cell `name` stands after the sections `sheet` holds so far, charged before it is made: an item and an attribute, and with the first the slot's record and its entry.
    fn note_place(&mut self, sheet: &mut Sheet, name: &str) -> Result<(), LimitError> {
        let sections = sheet.sections.len().to_string();
        let have = cell_places::noted(sheet).map_or(0, RawAttrs::len);
        let mut bytes = price::raw_attr_bytes(have, name.len(), sections.len());
        if have == 0 {
            let record = chunk(16usize.saturating_add(size_of::<ExtData<Kept>>())) as u64;
            let entry = push_bytes(0, size_of::<(Arc<str>, Kept)>()).saturating_add(price::arc_str(cell_places::KEY.len()));
            bytes = bytes.saturating_add(record).saturating_add(entry);
        }
        self.take_items(1)?;
        self.take_bytes(bytes)?;
        cell_places::note(sheet, name, &sections);
        Ok(())
    }
}
