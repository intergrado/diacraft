//! The cells of a page that its markup does not say, or that the reader works out of the size: the line jump code, whether the page grows by itself, its paper, and the way the paper is held where
//! the layout names none. An `.odg` says no line jump code and no Auto Size, and the program that wrote it drew no line jumps, so the reader gives every page `LineJumpCode` 0, `DrawingResizeType` 2
//! and its paper. A page with an entry in DiaCraft's data takes none of that: what the entry says is its cell, and where the entry says nothing the page has no such cell, as a new page has not.
//! A save makes a page's entry against what a read gives that page, so the reader and the writer take it off through one function.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{CellAddr, Sheet};

use crate::error::OdgError;
use crate::ext::docfile::LAYOUT_SIZE_CELLS;
use crate::ext::units;
use crate::read::Reader;

/// The cell the markup of no page says.
const CODE: &str = "LineJumpCode";

/// The cells that the reader works out and that an entry says instead.
const READERS: [&str; 3] = [CODE, "DrawingResizeType", "PaperKind"];

/// The way the paper is held, which is the reader's own where the layout names none.
const WAY: &str = "PrintPageOrientation";

/// Takes the cells `names` off the sheet the markup alone gives a page. A sheet that no one else holds is changed where it is: a file may have any number of entries for one page, and
/// none of them copies it again.
fn take_off<'n>(sheet: &mut Arc<Sheet>, names: impl IntoIterator<Item = &'n str>) {
    for name in names {
        if sheet.cells.get(name).is_some() {
            Arc::make_mut(sheet).remove_cell(&CellAddr::direct(name));
        }
    }
}

/// Whether `sheet` names the way its paper is held: 1 upright or 2 across.
pub(super) fn names_way(sheet: &Sheet) -> bool {
    sheet.cells.get(WAY).and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|way| way == 1.0 || way == 2.0)
}

/// What the entry of a page with the cells `page` is made against: the sheet the markup alone gives the page, `markup`, without the cells that the reader works out, and without the way its paper is
/// held. So an entry says the way of a page also where its layout names the same (`layout_way`), as the files of earlier releases have it. Only for a page that has no such cell, under a layout that
/// names one, the way stays, and the entry says that it is gone.
pub(super) fn under_entry(markup: &Arc<Sheet>, page: &Sheet, layout_way: bool) -> Arc<Sheet> {
    let says_gone = layout_way && page.cells.get(WAY).is_none();
    let mut under = Arc::clone(markup);
    take_off(&mut under, READERS.into_iter().chain((!says_gone).then_some(WAY)));
    under
}

/// The page cells that the layout of the page at `at` says, for an entry read over it, and whether the way its paper is held is of its size, which its layout does not say. A page on
/// a master page of its background page (`own_paper`) says its size alone.
pub(super) fn layout_cells(r: &Reader<'_>, at: Option<usize>, own_paper: bool) -> (&'static [&'static str], bool) {
    let sized_way = at.is_some_and(|at| r.gather.sized_ways.contains(&at));
    let names: &'static [&'static str] = &crate::write::PAGE_CELL_NAMES;
    let count = if own_paper { LAYOUT_SIZE_CELLS } else { names.len().saturating_sub(usize::from(sized_way)) };
    (names.get(..count).unwrap_or(names), sized_way)
}

/// The sheet of a page that the entry `child` is read over, without the cells that the reader works out, and without the way its paper is held where the layout names none (`sized_way`), with the
/// units the entry says on it.
pub(super) fn sheet_for_entry<'a>(r: &mut Reader<'_>, child: &El, sheet: &'a mut Arc<Sheet>, sized_way: bool) -> Result<&'a mut Sheet, OdgError> {
    take_off(sheet, READERS.into_iter().chain(sized_way.then_some(WAY)));
    units::entries::on_sheet(r, child, sheet, units::Of::Page)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/page_code/tests.rs"]
mod tests;
