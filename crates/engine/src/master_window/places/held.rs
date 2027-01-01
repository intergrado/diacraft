//! What a cell of a member, or of its group, says of a place or a size.

use diacraft_doc::{Cell, FormulaSlot};

use crate::draw::is_tie_to;

/// What a shape holds of its own in a cell of a place or a size.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Held {
    /// A number and no formula.
    Number(f64),
    /// A share of the size of the group it is in, with the number it comes to.
    Tie(f64),
    /// Another formula, a `GUARD` among them, with the number it comes to: the cell as it stands.
    Formula(Box<Cell>, f64),
}

impl Held {
    /// What `cell` says, for a shape in the group `group`: nothing for a cell it does not have, one it inherits, or one that holds no number.
    pub(super) fn of(cell: Option<&Cell>, group: u32) -> Option<Held> {
        let cell = cell?;
        let number = cell.value.as_ref().and_then(diacraft_doc::Value::number)?;
        match &cell.formula {
            FormulaSlot::Inherit => None,
            FormulaSlot::Absent | FormulaSlot::NoFormula => Some(Held::Number(number)),
            FormulaSlot::Local(f) if is_tie_to(&f.source, group) => Some(Held::Tie(number)),
            FormulaSlot::Local(_) => Some(Held::Formula(Box::new(cell.clone()), number)),
        }
    }

    /// The number the cell comes to.
    pub(super) fn number(&self) -> f64 {
        match self {
            Held::Number(n) | Held::Tie(n) | Held::Formula(_, n) => *n,
        }
    }

    /// The same kind of cell with another number. A formula of its own gives the number it gives.
    pub(super) fn with_number(&self, number: f64) -> Held {
        match self {
            Held::Number(_) => Held::Number(number),
            Held::Tie(_) => Held::Tie(number),
            Held::Formula(cell, was) => Held::Formula(cell.clone(), *was),
        }
    }
}
