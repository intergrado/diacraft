//! What is put on a cell from outside its shape: a comment on it, and glue to it. Both belong to the whole table.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::{Refused, page_before, table_holding};

/// Refuses a comment or a glued end that the edit put on a member of a table.
pub(super) fn refuse_on_cells(next: &Document, before: &Document) -> Result<(), Refused> {
    let had: HashSet<u32> = before.comments.iter().map(|comment| comment.id).collect();
    for comment in next.comments.iter().filter(|comment| !had.contains(&comment.id)) {
        if let Some(shape) = comment.shape {
            refused(next, comment.page, shape)?;
        }
    }
    for (at, page) in next.pages.iter().enumerate() {
        let was = page_before(before, at, page);
        if was.is_some_and(|was| was.connects == page.connects) {
            continue;
        }
        let old: HashSet<(u32, u32)> = was.map(|was| was.connects.iter().map(|c| (c.from_sheet, c.to_sheet)).collect()).unwrap_or_default();
        for connect in page.connects.iter().filter(|c| !old.contains(&(c.from_sheet, c.to_sheet))) {
            refused(next, page.id, connect.to_sheet)?;
        }
    }
    Ok(())
}

/// Refuses what was put on shape `id` of `page`, when it is a member of a table.
fn refused(doc: &Document, page: u32, id: u32) -> Result<(), Refused> {
    let table = table_holding(doc, page, id);
    if table == id { Ok(()) } else { Err(Refused::OnCell(table)) }
}
