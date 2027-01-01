//! The cells that the shapes of one group are written with, and those that are shares of its size again.

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, ShapeRef};

use super::Held;
use crate::draw::{Problem, Tie, retie, shape_mut};

/// The cells to write on the shapes of one group (or on a group itself, tied to the group round it).
#[derive(Default)]
pub(super) struct Writes {
    cells: Vec<(ShapeRef, &'static str, Option<Cell>)>,
    ties: Vec<Tie>,
}

impl Writes {
    /// Notes what is to be written so that the cell `name` of the shape at `at`, which holds `now`, holds `to`; a tie is written again where `regroup` says the size it is a share of has changed.
    pub(super) fn change(&mut self, at: &ShapeRef, name: &'static str, now: Option<&Held>, to: Option<&Held>, regroup: bool) {
        let tied = matches!(to, Some(Held::Tie(_)));
        if now == to && !(tied && regroup) {
            return;
        }
        let cell = match to {
            None => {
                self.cells.push((at.clone(), name, None));
                return;
            }
            Some(Held::Formula(cell, _)) => (**cell).clone(),
            Some(held) => Cell::inches(held.number()),
        };
        self.cells.push((at.clone(), name, Some(cell)));
        if let Some(tie) = tied.then(|| Tie::of(at.clone(), name)).flatten() {
            self.ties.push(tie);
        }
    }

    /// Ties of cells that are not written here, to be written again for the new size.
    pub(super) fn keep(&mut self, ties: impl IntoIterator<Item = Tie>) {
        self.ties.extend(ties);
    }

    pub(super) fn is_empty(&self) -> bool {
        self.cells.is_empty() && self.ties.is_empty()
    }

    /// The `ID`s of the shapes on page `page` that a cell is written on.
    pub(super) fn shapes(&self, doc: &Document) -> Vec<u32> {
        let mut ids: Vec<u32> = self.cells.iter().filter_map(|(at, ..)| doc.shape(at).map(|shape| shape.id)).collect();
        ids.dedup();
        ids
    }

    /// Writes the cells on page `page`, then ties them to the group `group`, whose `Width` and `Height` are `extent`.
    pub(super) fn apply(self, doc: &mut Document, page: u32, group: u32, extent: (f64, f64)) -> Result<(), Problem> {
        for (at, name, cell) in self.cells {
            let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("An instance went away while the update was written."))?;
            let addr = CellAddr::direct(name);
            match cell {
                Some(mut cell) => {
                    // A cell that says "No Formula" goes on saying it when only its number changes.
                    let marked = shape.sheet.cells.get(&CellName::new(name)).is_some_and(|was| matches!(was.formula, FormulaSlot::NoFormula));
                    if marked && matches!(cell.formula, FormulaSlot::Absent) {
                        cell.formula = FormulaSlot::NoFormula;
                    }
                    shape.counted_sheet().set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
                }
                None => {
                    shape.counted_sheet().remove_cell(&addr);
                }
            }
        }
        if !self.ties.is_empty() {
            retie(doc, group, &self.ties, extent)?;
        }
        Ok(())
    }
}
