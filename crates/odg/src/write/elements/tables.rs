//! The words, row heights and column widths a save writes into a table the file holds: only the changed paragraphs of the changed cells, the heights that go with the words,
//! and the picture beside the table taken out, or put back once the table has the words of its file again.

pub(in crate::write) mod anew;
mod anew_tracks;
mod cells;
mod columns;
mod made_styles;
pub(in crate::write) mod pictures;
mod repeats;
mod room;
mod rows;
pub(in crate::write) mod split;
mod tags;
mod words;

use std::sync::Arc;

use self::room::ROW_STYLES;
use crate::index::PageSource;
use crate::write::WriteError;
use crate::write::changes::compare::PageDiff;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::ScanPage;

pub(crate) use room::Room;
pub(crate) use rows::RowStyles;

/// The words of a refusal of a table whose element the save cannot find.
const WORDS_NO_TABLE: &str = "a table whose element the file does not hold as the drawing was read from it";

impl Editor<'_, '_> {
    /// Writes into each table of the page that the difference names what the save was told to write.
    pub(crate) fn write_tables(&mut self, page: &ScanPage, diff: &PageDiff) -> Result<(), WriteError> {
        let (PageSource::Page(at) | PageSource::MasterPage(at)) = diff.source;
        let edits = Arc::clone(&self.work.tables);
        for table in &diff.tables {
            let shape = page.shapes.get((table.ord as usize).saturating_sub(1)).copied();
            let (Some(edit), Some(shape)) = (edits.get(&table.key), shape) else { continue };
            let found = self.table_tags.iter().position(|tag| (tag.page_at, tag.shape) == (at, table.ord));
            let Some(tag) = found.and_then(|found| self.table_tags.get_mut(found)) else { return Err(WriteError::Mismatch(WORDS_NO_TABLE)) };
            let rows = std::mem::take(&mut tag.rows);
            let columns = std::mem::take(&mut tag.columns);
            self.write_cells(&rows, edit, (at, table.ord))?;
            self.write_row_heights(&rows, &edit.rows)?;
            self.write_column_widths(&columns, &edit.columns)?;
            if !edit.cells.iter().any(|cell| cell.differs) {
                continue;
            }
            if edit.puts_words_back() {
                self.put_pictures_back(&shape, (page, diff), table.key.1)?;
            } else {
                self.take_out_pictures(&shape, (u32::try_from(at).unwrap_or(u32::MAX), table.ord));
            }
        }
        Ok(())
    }

    /// Takes `bytes` of what is written into the tables of the part besides the rows and cells cut for them, before it is kept: the row styles, the names of styles and the paragraphs. A file can state each at any
    /// size, and a table takes one for each row or cell.
    fn take_room(&mut self, bytes: usize) -> Result<(), WriteError> {
        let limits = self.limits;
        let room = self.markup_room.get_or_insert_with(|| Room::of(limits));
        room.take_as(ROW_STYLES, bytes, self.work, limits)
    }
}
