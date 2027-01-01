//! The resolver's answer for a cell. An end cell that a sheet took away, one that says `No Formula` and holds no value, is no cell:
//! a shape that says so for its ends is two-dimensional, whatever its master holds.

use super::{Resolved, Resolver};
use crate::sheet::CellAddr;
use crate::sheet::cell::FormulaSlot;
use crate::sheet::sheet_ref::SheetRef;

/// The four cells that make a shape one-dimensional.
const END_CELLS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

impl<'a> Resolver<'a> {
    /// Where the cell at `addr` of the sheet `sheet` gets its formula and value. `None` when the sheet does not exist,
    /// or when the section or row the address is in is deleted at any step (`Del`): nothing in it is inherited either, and a master shape's own
    /// row reads the same as its instance's.
    ///
    /// The steps for a shape, in order, stopping at the first cell that ends the search (an expression, `No Formula`, or a value and no `F`; `Inh`
    /// does not):
    ///
    /// 1. the shape's own sheet;
    /// 2. for a cell with a family, the style that the shape's own link of that family names, also where the master's shape names the same one, and then from style to style along that family's link,
    ///    down to the root style (`plan.rs`);
    /// 3. the master shape it inherits from: its master, for an instance of a master with one top-level shape, and the shape named by `MasterShape`
    ///    in the master of its nearest ancestor holding `Master`, for a member (one level: a master shape's own `Master` is not followed);
    /// 4. the style: for a cell with a family, the style the master shape's link of that family names, or the sheet's own where there is no master, and then from style to
    ///    style along that family's link (at most `MAX_STYLE_STEPS`), to the root style; for a cell with no family that a style may hold, the root style;
    /// 5. the default, by the kind of value, or the printed formula of the few cells that read one.
    ///
    /// A page sheet, a master's page sheet and the document sheet have no master, and walk their own sheet, then the root style. A style walks
    /// itself, then its own links.
    pub fn resolve(&self, sheet: &SheetRef, addr: &CellAddr) -> Option<Resolved<'a>> {
        self.resolve_from(sheet, addr, false).filter(|found| !is_taken_away(addr, found))
    }
}

/// Whether `found`, the answer for `addr`, is an end cell that a sheet took away.
fn is_taken_away(addr: &CellAddr, found: &Resolved<'_>) -> bool {
    found.value.cell.is_none()
        && found.formula.cell.is_some_and(|cell| cell.formula == FormulaSlot::NoFormula)
        && addr.section.is_none()
        && END_CELLS.contains(&addr.cell.as_str())
}
