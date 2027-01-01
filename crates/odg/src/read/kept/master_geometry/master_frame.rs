//! What the frame of a master's shape gives its instances, held once for all of them.

use std::sync::Arc;

use diacraft_doc::{FormulaSlot, Shape, Value};

use super::master_cell::MasterCell;
use crate::ext::fingerprint::{Fp, master_frame_fp};
use crate::ext::frame_as_master::{FrameCell, NamedCells, is_a_formula};
use crate::read::values::cells::FORMULA_NODE_BYTES;
use crate::read::{ITEM_BYTES, cost};

/// What the frame of a master's shape gives its instances: the formulas that are more than a number, and their stamp.
pub(in crate::read) struct MasterFrame {
    pub(super) stamp: Fp,
    /// The `ID` of the shape in its master.
    pub(in crate::read) id: u32,
    cells: Vec<MasterCell>,
}

impl MasterFrame {
    pub(super) fn of(shape: &Shape) -> MasterFrame {
        let held = |cell: FrameCell| {
            let held = shape.sheet.cells.get(cell.name()).filter(|held| is_a_formula(held))?;
            let FormulaSlot::Local(formula) = &held.formula else { return None };
            let names = diacraft_formula::sheet_refs(&formula.source).into_iter().map(|(_, _, id)| id).collect();
            let value = held.value.as_ref().and_then(Value::number);
            Some(MasterCell { cell, formula: Arc::clone(formula), unit: held.unit.clone(), names, value })
        };
        MasterFrame { stamp: master_frame_fp(shape), id: shape.id, cells: FrameCell::ALL.into_iter().filter_map(held).collect() }
    }

    /// The items that what it holds is charged: a place for each cell, the tree and the text of its formula, and the names in it.
    pub(super) fn items(&self) -> usize {
        let bytes = self.cells.iter().map(|held| {
            let tree = held.formula.node_count().saturating_mul(FORMULA_NODE_BYTES);
            let names = if held.names.is_empty() { 0 } else { cost::held(held.names.capacity().saturating_mul(size_of::<u32>())) };
            tree.saturating_add(cost::text(held.formula.source.len())).saturating_add(names).saturating_add(cost::slot(size_of::<MasterCell>()))
        });
        bytes.fold(cost::held(size_of::<MasterFrame>()), usize::saturating_add).div_ceil(ITEM_BYTES)
    }

    /// The master's cell, or `None` where it holds no formula that is more than a number.
    pub(in crate::read) fn cell(&self, cell: FrameCell) -> Option<&MasterCell> {
        self.cells.iter().find(|held| held.cell == cell)
    }

    /// The cells that it has a formula for.
    pub(super) fn named(&self) -> NamedCells {
        self.cells.iter().fold(NamedCells::default(), |named, held| named.then(held.cell).unwrap_or(named))
    }
}
