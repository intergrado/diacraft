//! A shape's copies of its master shape's `Geometry` sections, as an item says them (item 5).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Cells, FormulaSlot, Row, Section, Value};

use crate::error::OdgError;
use crate::ext::as_master::{AsMaster, SectionWay, ValueWay};
use crate::read::{Reader, cost};

/// The sections the item gives a shape: a copy of each one it says the shape holds. `None` when it names a section `masters` has not exactly once, has a longer list than the section has
/// cells, or has a value for a cell with no formula, which is the master's constant.
pub(super) fn sections(r: &mut Reader, masters: &[Arc<Section>], item: &AsMaster, fits: bool) -> Result<Option<Vec<Arc<Section>>>, OdgError> {
    r.take_items(masters.len())?;
    let mut by_ix: HashMap<Option<u32>, Option<&Section>> = HashMap::with_capacity(masters.len());
    for section in masters {
        by_ix.entry(section.ix).and_modify(|twice| *twice = None).or_insert(Some(section));
    }
    let mut out = Vec::new();
    for way in &item.sections {
        let Some(Some(master)) = by_ix.get(&way.ix()) else { return Ok(None) };
        let SectionWay::Copy(_, values) = way else { continue };
        match copy(r, master, values, fits)? {
            Some(section) => out.push(Arc::new(section)),
            None => return Ok(None),
        }
    }
    Ok(Some(out))
}

/// Whether a section the item names has a cell with a formula and a saved value in the master: at another size that value is not the shape's, and a cell that inherits both reads as it.
pub(super) fn follows_the_size(r: &mut Reader, masters: &[Arc<Section>], item: &AsMaster) -> Result<bool, OdgError> {
    let named: HashSet<Option<u32>> = item.sections.iter().map(SectionWay::ix).collect();
    let cells = |section: &Section| section.rows.iter().map(|row| row.cells.len()).fold(section.cells.len(), usize::saturating_add);
    r.take_items(masters.iter().map(|section| cells(section)).fold(item.sections.len(), usize::saturating_add))?;
    let cached = |cell: &Cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit) && cell.value.is_some();
    let of_section = |section: &Section| section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values())).any(cached);
    Ok(masters.iter().filter(|section| named.contains(&section.ix)).any(|section| of_section(section)))
}

/// A copy of the section `master` with the shape's own `values`, charged before it is made. Nothing but the cells, the keys and the types is the shape's.
fn copy(r: &mut Reader, master: &Section, values: &[ValueWay], fits: bool) -> Result<Option<Section>, OdgError> {
    let count = master.rows.iter().map(|row| row.cells.len()).fold(master.cells.len(), usize::saturating_add);
    if values.len() > count {
        return Ok(None);
    }
    r.take_items(master.rows.len().saturating_mul(cost::ROW).saturating_add(cost::SECTION).saturating_add(cost::SECTION_CELLS))?;
    r.take_cells(count)?;
    r.take_bytes(values.iter().map(|value| if let ValueWay::Own(text) = value { text.len() } else { 0 }).fold(0, usize::saturating_add))?;
    let mut values = values.iter();
    let mut section = Section::new(master.name.as_str(), master.ix);
    section.del = master.del;
    let Some(cells) = copy_cells(&master.cells, &mut values, fits) else { return Ok(None) };
    section.cells = cells;
    for row in master.rows.iter() {
        let Some(cells) = copy_cells(&row.cells, &mut values, fits) else { return Ok(None) };
        section.rows.push(Arc::new(Row {
            name: row.name.clone(),
            ix: row.ix,
            row_type: row.row_type.clone(),
            del: row.del,
            cells,
            ..Row::default()
        }));
    }
    Ok(Some(section))
}

/// Copies of the cells in the order of their names, each taking the next of `values`.
fn copy_cells(masters: &Cells, values: &mut std::slice::Iter<'_, ValueWay>, fits: bool) -> Option<Cells> {
    let mut out = Cells::new();
    for (name, master) in masters.iter() {
        let cell = copy_cell(master, values.next().unwrap_or(&ValueWay::Masters), fits)?;
        // A cell of the master that says nothing gives the shape none.
        if cell.formula != FormulaSlot::Absent || cell.value.is_some() {
            out.insert(name.clone(), cell);
        }
    }
    Some(out)
}

/// The cell as an instance holds it: one with a formula inherits the formula and has the value it comes to on the shape, which at another size is not known, and any other is the master's constant.
fn copy_cell(master: &Cell, value: &ValueWay, fits: bool) -> Option<Cell> {
    let formula = match &master.formula {
        FormulaSlot::Local(_) | FormulaSlot::Inherit => FormulaSlot::Inherit,
        FormulaSlot::NoFormula => FormulaSlot::NoFormula,
        FormulaSlot::Absent => FormulaSlot::Absent,
    };
    let inherits = formula == FormulaSlot::Inherit;
    let value = match value {
        ValueWay::Missing | ValueWay::Own(_) if !inherits => return None,
        _ if inherits && !fits => None,
        ValueWay::Masters => master.value.clone(),
        ValueWay::Missing => None,
        ValueWay::Own(text) => Some(Value::from_text(text)),
    };
    Some(Cell { formula, value, unit: master.unit.clone(), ..Cell::default() })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/kept/master_geometry/copied/tests.rs"]
mod tests;
