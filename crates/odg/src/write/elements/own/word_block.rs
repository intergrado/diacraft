//! What a save says in DiaCraft's data of the cells of a text block that the markup gives, too.

use diacraft_doc::{CellName, Sheet};

use super::{Tier2Delta, Tier2Edit, carry};
use crate::ext::units::{Place, Units, lengths};
use crate::read::styling::words::{BLOCK_CELLS, DOWN_CELLS, Formulas, is_given};
use crate::read::values::names::Ns;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};

/// What the data of a shape says of the cells of its block of words ([`BlockEdit::cells`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct BlockEdit {
    /// The words of the shape run down, so the cells are those along the columns.
    pub down: bool,
    /// The markup gives a cell that the model holds, and the data is to say so where it holds anything ([`crate::ext::names::TEXT_BLOCK`]).
    pub of_markup: bool,
    /// What a custom shape written in place of the element gives the cells, and whether its words break where it has to say so (`fo:wrap-option`).
    pub as_custom: Option<(Option<Formulas>, Option<bool>)>,
}

impl BlockEdit {
    /// The cells that the markup gives the block of the shape: across it, or along the columns of words that run down.
    pub(crate) fn cells(&self) -> [&'static str; 3] {
        if self.down { DOWN_CELLS } else { BLOCK_CELLS }
    }

    /// The `fo:wrap-option` that a custom shape written in place of the element says, where its chain of styles says another.
    pub(crate) fn wrap_of_custom(&self) -> Option<Op> {
        self.as_custom.as_ref().and_then(|(_, breaks)| *breaks).map(wrap_option)
    }
}

impl Tier2Edit {
    /// Carries each cell of the block that the markup does not give as the model `sheet` has it, and lets go of what the data held of the others. With no `given`, each cell is carried.
    pub(crate) fn settle_block(&mut self, given: Option<&Formulas>, sheet: &Sheet) {
        let names = self.block.cells();
        forget_cells(&mut self.delta, &names);
        self.rebuilt.retain(|name| !names.contains(name));
        self.block.of_markup = false;
        for (at, name) in names.into_iter().enumerate() {
            let key = CellName::new(name);
            let cell = sheet.cells.get(&key);
            let text = given.and_then(|given| given.get(at)).and_then(Option::as_deref);
            if given.is_some() && is_given(cell, text) {
                self.block.of_markup |= text.is_some();
                self.rebuilt.push(name);
            } else {
                carry(&mut self.delta, &key, cell);
            }
        }
    }
}

/// Takes the units of the cells of the block that the markup gives, `rebuilt`, out of those that the data names, where a read gives the cell the unit anyway: that of the shape's width, or of its
/// height for the cells along the columns.
pub(crate) fn let_go_of_units(units: &mut Units, rebuilt: &[&'static str], sheet: &Sheet) {
    for (names, side) in [(BLOCK_CELLS, "Width"), (DOWN_CELLS, "Height")] {
        let of_the_side = sheet.cell(side).and_then(|cell| cell.unit.clone());
        let is_given = |name: &str| names.contains(&name) && rebuilt.contains(&name);
        units.cells.retain(|(place, unit)| !matches!(place, Place::Cell(name) if is_given(name) && lengths::same(unit, &of_the_side)));
    }
}

/// `fo:wrap-option`, which says whether the words of a custom shape break.
pub(crate) fn wrap_option(breaks: bool) -> Op {
    Op { prop: GRAPHIC, ns: Ns::Fo, local: "wrap-option", val: Val::Text(if breaks { "wrap" } else { "no-wrap" }.to_owned()) }
}

/// Takes the cells `names` out of the change.
pub(crate) fn forget_cells(delta: &mut Tier2Delta, names: &[&str]) {
    for name in names {
        delta.cells.remove(*name);
    }
    delta.removed_cells.retain(|name| !names.contains(&name.as_str()));
}
