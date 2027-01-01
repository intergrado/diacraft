//! A row that a shape reads, as cells of a row of its own: what a new row that stands for it holds (`docs/commands/format.md`).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_formula::{rename_sheets, sheet_refs};

use super::{Resolved, Resolver, Source};
use crate::parts::shape::{Shape, ShapeType};
use crate::sheet::cell::{Cell, FormulaSlot};
use crate::sheet::name::CellName;
use crate::sheet::sheet_ref::SheetRef;
use crate::sheet::{CellAddr, RowKey, SectionKey};

impl Resolved<'_> {
    /// What was found, as a cell of a sheet's own: the formula as written and the value as saved, wherever each was found. An automatic colour stays one. `None` for a cell that says neither.
    pub fn own_cell(&self) -> Option<Cell> {
        let formula = self.formula.cell.map_or(FormulaSlot::Absent, |cell| match &cell.formula {
            FormulaSlot::Local(formula) => FormulaSlot::Local(Arc::clone(formula)),
            FormulaSlot::NoFormula => FormulaSlot::NoFormula,
            FormulaSlot::Absent | FormulaSlot::Inherit => FormulaSlot::Absent,
        });
        if formula == FormulaSlot::Absent && self.value.cell.is_some_and(Cell::is_automatic_colour) {
            return Some(Cell::automatic_colour());
        }
        let value = self.value.cell.and_then(|cell| cell.value.clone());
        if value.is_none() && formula == FormulaSlot::Absent {
            return None;
        }
        let unit = self.formula.cell.and_then(|cell| cell.unit.clone()).or_else(|| self.value.cell.and_then(|cell| cell.unit.clone()));
        Some(Cell { formula, value, unit, ..Cell::default() })
    }

    /// [`Resolved::own_cell`] for a sheet that says the cell itself from then on: a formula that names a sheet of the master it was found on names another one there, so the cell holds its value alone.
    pub fn own_cell_here(&self) -> Option<Cell> {
        let mut cell = self.own_cell()?;
        if self.rebind.is_some() && cell.formula.text().is_some_and(diacraft_formula::may_name_a_sheet) {
            cell.formula = FormulaSlot::Absent;
        }
        (cell.value.is_some() || cell.formula != FormulaSlot::Absent).then_some(cell)
    }
}

impl Resolver<'_> {
    /// `found`, the answer for a shape, as a cell that the shape holds itself from then on and that reads as it did: a formula of its master names the shapes of the page that stand for the master's,
    /// and one that names a shape which none stands for is left out, so that the cell holds its value alone. The value that a master or a style saved beside a call that answers for
    /// each shape is not this one's ([`Resolved::inherits_instance_cache`]), and is left out.
    pub fn own_cell_of(&self, found: &Resolved<'_>) -> Option<Cell> {
        let mut cell = found.own_cell()?;
        if found.inherits_instance_cache() {
            cell.value = None;
        }
        let Some((rebind, text)) = found.rebind.as_ref().zip(cell.formula.text()) else { return Some(cell) };
        let named = sheet_refs(text);
        if named.is_empty() {
            return Some(cell);
        }
        let stands = |(_, _, id): (usize, usize, u32)| Some((id, self.shape(&self.rebind(rebind, id)?)?.id));
        let stands: Option<HashMap<u32, u32>> = named.into_iter().map(stands).collect();
        let renamed = stands.and_then(|stands| rename_sheets(text, |id| stands.get(&id).copied()));
        cell.formula = renamed.map_or(FormulaSlot::Absent, |text| Cell::with_formula(&text, None).formula);
        (cell.value.is_some() || cell.formula != FormulaSlot::Absent).then_some(cell)
    }

    /// Puts in `cells` each cell that the row `ix` of `section` holds for `sheet` and that they lack: what the sheet, its master and its styles give the row, and then what the
    /// root style gives a shape with no link to a style, which the renderer reads in their place. A look at each layer and the row's place in it, with no other row of the section read. → how many cells
    /// were looked up.
    pub fn row_as_own_cells(&self, sheet: &SheetRef, section: &SectionKey, ix: u32, cells: &mut BTreeMap<CellName, Cell>) -> usize {
        let root = matches!(sheet, SheetRef::Shape(_)).then_some(SheetRef::Style(0));
        let mut looked = 0usize;
        for at in [Some(sheet), root.as_ref()].into_iter().flatten() {
            for name in self.row_cell_names(at, section, &RowKey::Ix(ix)).unwrap_or_default() {
                looked = looked.saturating_add(1);
                if cells.contains_key(&name) {
                    continue;
                }
                let addr = CellAddr { section: Some(section.clone()), row: Some(RowKey::Ix(ix)), cell: name.clone() };
                if let Some(cell) = self.resolve(at, &addr).and_then(|found| found.own_cell_here()) {
                    cells.insert(name, cell);
                }
            }
        }
        looked
    }

    /// Whether the shape at `sheet` is a group whose words on the `Character` row `ix` have a colour that **nobody chose**: the root style's, or none. On a theme such words are drawn in the colour that
    /// reads on the group's members, and a constant in its place would be a colour that somebody chose: a new row that stands for this one holds the colour as inherited, its value beside
    /// it.
    pub fn group_colour_is_unchosen(&self, sheet: &SheetRef, ix: u32) -> bool {
        let is_group = |shape: &Shape| shape.kind == ShapeType::Group || !shape.children.is_empty();
        let colour = || self.resolve(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(ix), "Color"));
        let is_unchosen = |found: Resolved<'_>| matches!(found.formula.source, Source::Style { id: 0, .. } | Source::Default) && !found.reads_theme();
        matches!(sheet, SheetRef::Shape(at) if self.shape(at).is_some_and(|shape| is_group(shape))) && colour().is_some_and(is_unchosen)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/sheet/resolve/own_row/tests.rs"]
mod tests;
