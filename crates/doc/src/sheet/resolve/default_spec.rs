//! What a cell found nowhere is, by the catalogue and, for a cell of a `Geometry` row, by the row's type.

use std::sync::Arc;

use super::Resolver;
use crate::catalogue::{CellInfo, geometry_kind};
use crate::sheet::sheet_ref::SheetRef;
use crate::sheet::value::ValueKind;
use crate::sheet::{CellAddr, RowKey, SectionKey, Sheet};

/// What a cell found nowhere is, and the formula a few cells read instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefaultSpec {
    pub kind: ValueKind,
    /// The printed formula some cells read in place of the default: the six `Text Transform` cells that print one and the
    /// two picture size cells. `calc` evaluates it on the sheet asked.
    pub formula: Option<&'static str>,
    /// Whether the cell is a share of the shape's width or height ([`geometry_kind`]): a plain number of its own kind, so that no result written into it
    /// gives it a unit.
    pub share: bool,
}

impl DefaultSpec {
    /// The default of the cell at `addr` of `sheet`, which holds `local`, whose catalogue entry is `info`. A cell of a `Geometry` row is a share or not by its row's
    /// type.
    pub(super) fn of<'a>(res: &Resolver<'a>, sheet: &SheetRef, local: &'a Sheet, addr: &CellAddr, info: &CellInfo) -> DefaultSpec {
        let plain = DefaultSpec { kind: info.kind, formula: info.default_formula, share: false };
        let (Some(section), Some(row)) = (&addr.section, &addr.row) else { return plain };
        // Only these cells may be a share: every other cell costs no look at its row.
        if section.name.as_str() != "Geometry" || !matches!(addr.cell.as_str(), "X" | "Y" | "A" | "B" | "C" | "D") {
            return plain;
        }
        let row_type = geometry_row_type(res, sheet, local, section, row);
        let kind = geometry_kind(row_type.as_deref(), addr.cell.as_str());
        DefaultSpec { kind, share: kind != info.kind, ..plain }
    }
}

/// The type `T` of a row: that of the sheet's own row, else of the row of the master shape that the sheet stands for.
fn geometry_row_type<'a>(res: &Resolver<'a>, sheet: &SheetRef, local: &'a Sheet, section: &SectionKey, row: &RowKey) -> Option<Arc<str>> {
    let type_on =
        |held: &'a Sheet| res.find_section(held, section).and_then(|found| res.find_row(found, row)).and_then(|found| found.row_type.clone());
    type_on(local).or_else(|| {
        let SheetRef::Shape(at) = sheet else { return None };
        let step = res.master_step(at).ok()??;
        type_on(res.sheet(&SheetRef::Shape(step.shape))?)
    })
}
