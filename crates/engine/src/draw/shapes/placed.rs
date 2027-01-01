//! What is worked out again on a figure that a drop put on the page.
//!
//! A figure that is dropped inherits the results of its master, which are its own where the formulas read the figure alone. A formula that reads where the figure stands, or the scale of the
//! page, gives another result on this page than on the master's: it is worked out on the figure.

use diacraft_calc::formula_cells;
use diacraft_doc::{Document, Owner, ShapeRef, SheetRef};
use diacraft_formula::Formula;

use super::{Writes, drop_scale};
use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::route::P;

/// The functions that carry a point between the page and the shape whose formula calls them.
const OF_THE_PLACE: [&str; 2] = ["LOC", "PAR"];

/// Works out what the master's results do not say of the shape `id`, which a drop put last on the page, and what reads the cells the drop wrote. → the size the shape has, for a drop that `writes`
/// scaled, whose pin is put where the new box has its middle at `centre`.
pub(super) fn settle(doc: &mut Document, page: u32, id: u32, centre: P, writes: &Writes) -> Result<Option<P>, Problem> {
    let last = doc.page(page).and_then(|page| u32::try_from(page.shapes.len()).ok()?.checked_sub(1));
    let at = ShapeRef::top(Owner::Page(page), last.ok_or_else(|| Problem::failed("the new shape went away"))?);
    let scaled = writes.factor.is_some();
    let by_scale = scaled || writes.other_scale;
    let cells = formula_cells(doc, &at, |formula| reads_the_place(formula) || by_scale && drop_scale::reads_the_scale(formula));
    drop_scale::recalculate(doc, page, cells)?;
    if !scaled {
        return Ok(None);
    }
    drop_scale::settle(doc, page, id, Some(centre), &writes.names())?;
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at));
    Ok(Some((reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))))
}

/// Whether a formula reads where its shape stands: an evidence marker's line ends on the origin of the page wherever the marker is.
fn reads_the_place(formula: &Formula) -> bool {
    formula.calls_any(&OF_THE_PLACE)
}
