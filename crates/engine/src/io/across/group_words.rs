//! **A group that holds words of its own takes its typing itself, as a VSDX file says it** (`docs/commands/file.md`). An earlier version wrote on the group itself the words that
//! a command gave a master of DiaCraft's own, while typing on such a group goes to its member (`IsTextEditTarget` 0 of the master). Another program that opens the file types on the member,
//! and both show. So the save gives that group `IsTextEditTarget` 1 of its own: the words stay where they are and look as they did.
//!
//! * **Only an instance of a master of DiaCraft's own** is given it, whose typing goes by the master's cell (no cell of its own), that shows words and whose member shows none. A drawing of
//!   another program is left as it is, and so is a group whose member shows words as well.
//! * **It is the file's and not the drawing's**: [`put_in`] gives the cell to the copy that is written, and the list of what it gave takes it off a drawing that becomes what the file reads as.
//! * A save into the drawing's own file leaves a page that no edit touched as the file holds it. A Save As mends every page.

use diacraft_doc::{Cell, CellAddr, Document, MAX_SHAPE_DEPTH, Origin, Owner, ShapeList, ShapeRef, ShapeType, SheetRef, Value};
use diacraft_vsdx::AddedCells;

use super::untouched::is_the_same_page;
use crate::draw::{Reader, typing_member, words_shown};
use crate::stencil::known_master;

const CELL: &str = "IsTextEditTarget";

/// The drawing with the cell on each group that keeps its own words, and the list of the cells given. `None` when no group needs one. `file` is the drawing as its file reads, for a save into
/// that file, whose untouched pages keep their bytes; `None` for a new file and for a Save As.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>) -> Option<(Document, AddedCells)> {
    let mut found: Vec<ShapeRef> = Vec::new();
    let reader = Reader::new(doc);
    for page in doc.pages.iter() {
        if file.and_then(|file| file.page(page.id)).is_some_and(|there| is_the_same_page(page, there)) {
            continue;
        }
        look(&reader, &page.shapes, &mut ShapeRef { owner: Owner::Page(page.id), path: Vec::new() }, &mut found);
    }
    let cells = found.into_iter().map(|at| (SheetRef::Shape(at), CellAddr::direct(CELL), Cell::constant(Value::from_text("1")))).collect();
    let mut given = AddedCells::default();
    given.set_all(doc, cells).map(|with| (with, given))
}

/// The shapes of `list`, which stand below `at`, and theirs, that keep their own words.
fn look(reader: &Reader<'_>, list: &ShapeList, at: &mut ShapeRef, found: &mut Vec<ShapeRef>) {
    if at.path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    for place in 0..list.len() {
        let (Some(shape), Ok(step)) = (list.get(place).filter(|shape| !shape.del), u32::try_from(place)) else { continue };
        at.path.push(step);
        if shape.kind == ShapeType::Group && keeps_its_words(reader, shape, at) {
            found.push(at.clone());
        }
        look(reader, &shape.children, at, found);
        at.path.pop();
    }
}

/// Whether the group `shape` at `at` is an instance of a master of DiaCraft's own that shows words of its own while its typing goes, by the master's cell, to a member that shows none.
fn keeps_its_words(reader: &Reader<'_>, shape: &diacraft_doc::Shape, at: &ShapeRef) -> bool {
    // The cheap tests first: most shapes have no text of their own. A cell that only says what the master says (`F="Inh"`) is none of the shape's own.
    let own_cell = shape.sheet.cell(CELL).is_some_and(|cell| cell.origin() == Origin::Local);
    if shape.text.as_ref().is_none_or(|text| text.parts.is_empty()) || own_cell {
        return false;
    }
    let ours = shape.master.and_then(|id| reader.doc().master(id)).is_some_and(|master| known_master(master).is_some());
    if !ours || !words_shown(reader, at) {
        return false;
    }
    let member = typing_member(reader, at);
    member != *at && !words_shown(reader, &member)
}
