//! The tables of the drawing whose words changed, put on the pages of the difference: a table the file holds is written into by the save, whether or not anything else of its shape changed.

use diacraft_doc::Document;

use super::Diff;
use crate::index::ShapeIndex;
use crate::table::edit::TableEdits;

/// A table of a shape of the file into which the save writes words or heights.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TableDiff {
    /// The frame's ordinal on its page.
    pub ord: u32,
    /// The `ID` of the page and of the table's shape, which its edit is found by.
    pub key: (u32, u32),
}

/// Puts each table of `edits` that the file holds, and into which there is something to write, on the difference of its page. A table the file lacks is written with its shape.
pub(in crate::write) fn mark(diff: &mut Diff, doc: &Document, held: &ShapeIndex, edits: &TableEdits) {
    if edits.is_empty() {
        return;
    }
    let mut keys: Vec<(u32, u32)> = edits.iter().filter(|(_, edit)| edit.writes_into_file()).map(|(key, _)| *key).collect();
    keys.sort_unstable();
    for page in &mut diff.pages {
        let (Some(held_at), Some(model)) = (page.held_at, doc.pages.get(page.page_at)) else { continue };
        let of_page = keys.iter().filter(|(page_id, _)| *page_id == model.id);
        page.tables = of_page.filter_map(|&key| Some(TableDiff { ord: held.ordinal(held_at, key.1)?, key })).collect();
    }
}
