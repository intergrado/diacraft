//! One edit that keeps the words of a shape in their place when the shape is turned over.

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Value, WriteOrigin};

use crate::stencil::number_text;

/// What becomes of a cell of the words.
#[derive(Debug, Clone)]
pub(in crate::draw::connect::reverse) enum WordsEdit {
    /// The cell is written.
    Write(CellWrite),
    /// The cell goes, and the shape has what its master gives it.
    GiveBack(CellAddr),
}

impl WordsEdit {
    /// The cell the edit is of.
    pub(in crate::draw::connect::reverse) fn addr(&self) -> &CellAddr {
        match self {
            WordsEdit::Write(write) => &write.addr,
            WordsEdit::GiveBack(addr) => addr,
        }
    }

    pub(super) fn number(name: &str, value: f64) -> WordsEdit {
        WordsEdit::cell(name, CellEdit::Value(Value::from_text(&number_text(value))))
    }

    pub(super) fn cell(name: &str, edit: CellEdit) -> WordsEdit {
        WordsEdit::Write(CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing })
    }
}
