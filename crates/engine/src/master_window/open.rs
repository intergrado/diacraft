//! What a master window holds when it opens.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Comments, Document, Master, Page, SharedVec, Sheet, SheetRef, Value};
use diacraft_native::fragment::SETTINGS_CHILD;

use crate::draw::Problem;
use crate::draw::handwriting::drop_mark;
use crate::text::shown;

/// The `ID` of the one page of a master window: the master's part, the page its shapes are on.
pub(crate) const WINDOW_PAGE: u32 = 1;

/// The most characters of a master's name a window's title and its page's name keep.
const MOST_NAME_CHARS: usize = 64;

/// Whether a page grows by itself: a page that says nothing does.
const RESIZE: &str = "DrawingResizeType";

/// A master's name for a title: its `Name`, else its `NameU`, else "Master" and its `ID`.
pub(crate) fn title_of(master: &Master) -> String {
    let name = [master.name.as_deref(), master.name_u.as_deref()].into_iter().flatten().map(str::trim).find(|n| !n.is_empty());
    name.map_or_else(|| format!("Master {}", master.id), |n| shown(n, MOST_NAME_CHARS))
}

/// The document of a window of the master at `at` in `owner`: one page, the master's, whose page sheet and shapes (with the `ID`s they have in the master) and connects are the master's.
///
/// The window shares what the owner holds beside masters and pages (the styles, themes, colours, faces and settings), so that the shapes look as they do in the drawing and a style the person
/// makes in the window is brought into the owner by Update. It holds no master (a master dropped in the window is the window's own, and is made plain when the window is updated), no comment and
/// no kept part of a package: it is never saved.
pub(crate) fn window_document(owner: &Document, at: usize) -> Result<Document, Problem> {
    let master = owner.masters.get(at).ok_or_else(|| Problem::failed("the master is no longer there"))?;
    let mut doc = bare(owner);
    doc.pages = SharedVec::from_vec(vec![Arc::new(page_of(master))]);
    Ok(doc)
}

/// `owner` with no master, page, comment or kept part of a package: what a master's page is drawn with.
pub(crate) fn bare(owner: &Document) -> Document {
    let mut doc = owner.clone();
    doc.masters = SharedVec::new();
    doc.pages = SharedVec::new();
    doc.parts = SharedVec::new();
    doc.comments = Comments::new();
    doc.vsdx = None;
    // A master's shapes are on no page of the drawing: they have no simulation and no settings of other programs, and a copy from a window of the master takes
    // none. Data of another version stays as it is, so the answers are not looked at.
    for child in ["simulation", SETTINGS_CHILD] {
        let _ = doc.set_diacraft_child_as_given(child, None);
    }
    // The words of a master keep their face in its own window.
    drop_mark(&mut doc, &SheetRef::Document);
    doc
}

/// The page of a master: its page sheet, shapes and connects, `ID` [`WINDOW_PAGE`].
pub(crate) fn page_of(master: &Master) -> Page {
    let mut page = Page::new(WINDOW_PAGE, &title_of(master));
    page.sheet = Arc::clone(&master.sheet);
    keep_size(&mut page.sheet);
    page.connects = master.connects.clone();
    let shapes = master.shapes.clone();
    page.edit_shapes(|list| *list = shapes);
    page
}

/// Says on `sheet`, the sheet of a page made in memory to hold shapes (a master's window, the page a master is made on), that it does not grow by itself, where it says nothing: a page that
/// says nothing has Auto Size on, and a growth would carry the shapes.
pub(crate) fn keep_size(sheet: &mut Arc<Sheet>) {
    if sheet.cells.get(RESIZE).is_none() {
        // (A sheet that takes no more cells is a full one, and is left as it is.)
        Arc::make_mut(sheet).set_cell(&CellAddr::direct(RESIZE), off()).ok();
    }
}

/// The page sheet `sheet` of a master's window as the master holds it: without the cell that [`keep_size`] gave it, where the master's own sheet `held` says nothing.
pub(crate) fn as_the_master_holds(sheet: &Arc<Sheet>, held: &Sheet) -> Arc<Sheet> {
    let mut sheet = Arc::clone(sheet);
    if held.cells.get(RESIZE).is_none() && sheet.cells.get(RESIZE) == Some(&off()) {
        Arc::make_mut(&mut sheet).remove_cell(&CellAddr::direct(RESIZE));
    }
    sheet
}

/// The cell of a page that does not grow by itself.
fn off() -> Cell {
    Cell::constant(Value::from_text("2"))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/master_window/open/tests.rs"]
mod tests;
