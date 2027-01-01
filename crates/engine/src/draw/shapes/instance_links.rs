//! The style links of a shape that becomes an instance of a master. A link of its own goes before the master's cells of that family, so an instance that a
//! command makes has none: it takes its look from the shape of its master.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Links, Lookup, MAX_MASTER_CELLS, MasterCells, Owner, Resolver, Shape, ShapeRef, Sheet, TooManyCells};

use crate::draw::{Problem, shape_mut};
use crate::theme::theme_style_id;

/// The refusal of a command that would read more cells of masters than one may.
pub(crate) fn too_many(_: TooManyCells) -> Problem {
    Problem::failed(format!("the shapes take more than {MAX_MASTER_CELLS} cells from their masters: give the style to fewer shapes at a time"))
}

/// Takes the links off `shape`, which was made as a shape of no master is, with links to the root or to its master's own styles.
pub(crate) fn leave_to_the_master(shape: &mut Shape) {
    if shape.sheet.links != Links::default() {
        shape.counted_sheet().sheet.links = Links::default();
    }
}

/// Makes `shape` an instance of the master `master`, with no link of its own.
pub(crate) fn make_instance(shape: &mut Shape, master: u32) {
    (shape.master, shape.master_shape) = (Some(master), None);
    leave_to_the_master(shape);
}

/// Leaves the look of `old`, a copy of the shape at `at` of `doc`, to the master that it is changed to (`docs/commands/shapes.md`). A shape with no master has the links of the tool that
/// drew it. One that follows the theme by links of its own holds what its master says ([`MasterCells::hidden_by`]) for them. Both go: they are no choice of a person. `left` is how many cells of masters the
/// command may still look at.
pub(crate) fn leave_to_the_next_master(doc: &Document, at: &ShapeRef, old: &mut Shape, left: &mut u64) -> Result<(), Problem> {
    if old.master.is_none() && old.master_shape.is_none() {
        leave_to_the_master(old);
        return Ok(());
    }
    let Some(theme) = theme_style_id(doc).filter(|theme| *theme != 0) else { return Ok(()) };
    let own = old.sheet.links;
    let kept = |themed: bool| {
        let link = |link: Option<u32>| link.filter(|id| (*id == theme) == themed);
        Links { line: link(own.line), fill: link(own.fill), text: link(own.text) }
    };
    let themed = kept(true);
    if themed == Links::default() {
        return Ok(());
    }
    let held = held_for_the_master(doc, at, themed, left)?;
    let mut counted = old.counted_sheet();
    counted.sheet.links = kept(false);
    for (addr, theirs) in held {
        let is_held = matches!(counted.sheet.lookup(&addr), Lookup::Found(cell) if says_the_same(cell, &theirs));
        if is_held {
            counted.remove_cell(&addr);
        }
    }
    Ok(())
}

/// The cells that the shape at `at` was given for its links `links`, those that these hide: what its master says there.
fn held_for_the_master(doc: &Document, at: &ShapeRef, links: Links, left: &mut u64) -> Result<Vec<(CellAddr, Cell)>, Problem> {
    let Owner::Page(page) = at.owner else { return Ok(Vec::new()) };
    let mut bare = doc.clone();
    shape_mut(&mut bare, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?.sheet = Arc::new(Sheet::default());
    let res = Resolver::new(&bare);
    let mut cells = MasterCells::new(&res, *left);
    let held = cells.hidden_by(at, links).map_err(too_many)?;
    *left = cells.left();
    Ok(held)
}

/// Whether a cell of a shape says what the one of its master does: the same formula, whatever it was worked out to, or the same value.
fn says_the_same(cell: &Cell, theirs: &Cell) -> bool {
    let (own, said) = (cell.formula.text(), theirs.formula.text());
    own == said && (said.is_some() || cell.value == theirs.value)
}
