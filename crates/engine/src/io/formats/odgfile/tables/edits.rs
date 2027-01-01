//! What a save writes into the tables of a drawing: the cells whose words are no longer the file's, and the heights of the rows and frames that go with them. It reads the
//! drawing as the window holds it, the groups of the cells, and the drawing as it was last read or saved.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Page, Shape, looks_stamp, word_looks_stamp, words_stamp};
use diacraft_odg::table::edit::{CellEdit, TableEdit, TableEdits};

use super::Opened;
use super::found::{Member, Table, members, tables_of};
use super::frames::{Frame, Frames};
use super::heights::{Asked, FileRows, Files, heights, page_factor};
use super::widths::widths;

/// What a save does with the tables of a drawing.
pub(crate) struct Planned {
    /// What is written into the tables.
    pub words: TableEdits,
    /// The frames of the two drawings the writer is given.
    pub frames: Frames,
    /// What the file holds of the tables once the save has written.
    pub files: Files,
}

/// What a save of `doc` does with its tables, `baseline` the drawing as it was last read or saved and `opened` what is kept of the file's.
pub(crate) fn edits(doc: &Document, baseline: Option<&Document>, opened: &Opened) -> Planned {
    let mut out = Planned { words: TableEdits::new(), frames: Frames::new(), files: opened.files.clone() };
    for page in doc.pages.iter() {
        let before = baseline.and_then(|baseline| baseline.pages.iter().find(|held| held.id == page.id));
        let held = before.map(|before| tables_of(before)).unwrap_or_default();
        let held: HashMap<u32, &Table<'_>> = held.iter().map(|table| (table.group.id, table)).collect();
        for table in &tables_of(page) {
            // A group whose places or looks are no longer its table's is saved as a group of shapes.
            if table.mark.looks != looks_stamp(table.group.children.iter().map(|member| &**member)) {
                continue;
            }
            plan(doc, (page, before.unwrap_or(page)), table, held.get(&table.group.id).copied(), opened, &mut out);
        }
    }
    out
}

/// Adds to `out` what the save does with one table.
fn plan(doc: &Document, (page, before): (&Page, &Page), table: &Table<'_>, was: Option<&Table<'_>>, opened: &Opened, out: &mut Planned) {
    let group = table.group;
    // Words that another program changed count as changed in every cell.
    let every = table.mark.words != words_stamp(group.children.iter().map(|member| &**member));
    let cells = members(group);
    let cells_before = was.map(|was| members(was.group)).unwrap_or_default();
    let (edits, listed, changed) = changed_cells(&cells, &cells_before, every);
    let key = (page.id, group.id);
    let asked = Asked {
        doc,
        page,
        table,
        cells: &cells,
        was: was.map(|was| (was, cells_before.as_slice())),
        was_factor: page_factor(before),
        file: file_of((page, before), table, was, opened),
        listed: &listed,
        changed,
    };
    let columns = widths(page, table, was.map(|was| (was, page_factor(before))));
    // (An edit marks each cell it changes, and an undo gives back the cells without the marks.)
    let as_read = !every && cells.iter().all(|cell| cell.mark.old_height.is_none());
    let mut edit = TableEdit { cells: edits, columns, as_read, ..TableEdit::default() };
    if let Some(heights) = heights(&asked) {
        edit.rows = heights.rows;
        let unchanged = was.is_some_and(|was| was.group == group);
        out.frames.insert(key, Frame { unchanged, ..heights.frame });
        out.files.insert(key, heights.file);
    }
    if !edit.cells.is_empty() || !edit.rows.is_empty() || !edit.columns.is_empty() {
        out.words.insert(key, edit);
    }
}

/// The cells that are listed to the writer, and whether any of them has words the file lacks.
fn changed_cells<'a, 'd>(cells: &'a [Member<'d>], before: &[Member<'d>], every: bool) -> (Vec<CellEdit>, Vec<&'a Member<'d>>, bool) {
    let (mut edits, mut listed, mut changed) = (Vec::new(), Vec::new(), false);
    let held: HashMap<(u32, u32), &Member<'d>> = before.iter().map(|old| ((old.mark.row, old.mark.column), old)).collect();
    for cell in cells {
        let old = held.get(&(cell.mark.row, cell.mark.column)).copied();
        let marked = every || cell.mark.old_height.is_some();
        // Bold on a whole cell changes the rows that give the words their look, not the words.
        let differs = old.map_or(marked, |old| old.shape.text != cell.shape.text || word_looks_stamp(old.shape) != word_looks_stamp(cell.shape));
        changed |= differs;
        if differs || marked {
            listed.push(cell);
            edits.push(CellEdit {
                row: cell.mark.row,
                column: cell.mark.column,
                spans: (cell.mark.rows_spanned, cell.mark.columns_spanned),
                old: old.map(|old| Arc::clone(old.shape)),
                new: Arc::clone(cell.shape),
                differs,
            });
        }
    }
    (edits, listed, changed)
}

/// The heights that the file holds of the table: what a save wrote, else the rows the file stated when it was opened and the height of its frame. A table the file does not hold yet has the frame
/// that the drawing has.
fn file_of((page, before): (&Page, &Page), table: &Table<'_>, was: Option<&Table<'_>>, opened: &Opened) -> FileRows {
    let key = (page.id, table.group.id);
    if let Some(file) = opened.files.get(&key) {
        return file.clone();
    }
    let height = |shape: &Shape| shape.sheet.cell("Height").and_then(|cell| cell.value.as_ref()?.number());
    let frame = opened.objects.get(&key).and_then(|object| height(object)).or_else(|| was.and_then(|was| height(was.group)));
    let frame = frame.or_else(|| height(table.group)).unwrap_or_default() * page_factor(before);
    // A new size of a table can have stated other rows in its mark; the file has those of the drawing as it was read or saved.
    let stated = was.map_or(&table.mark, |was| &was.mark).row_heights.clone();
    FileRows { stated, frame }
}
