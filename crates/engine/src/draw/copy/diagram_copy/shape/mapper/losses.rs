//! What a shape is counted for as lost, whatever it is (M-OUT-WARN): behaviour, protection the file has no place for, and a container or list.
//! A shape that goes back by its library name is counted only for the rows and locks of its own sheet: what its master brings was never in the file, and an open brings it
//! again.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Origin, RowKey, SectionKey, Shape, SheetRef};
use diacraft_mxfile::block::WIDTH_ROW;

use super::{LOCK_CELLS, Mapper, drawn_as_master};
use crate::draw::connectors::block::block_of;
use crate::draw::read::Reader;

/// The sections whose rows are behaviour of a shape.
const BEHAVIOUR_SECTIONS: [&str; 3] = ["Actions", "Control", "ActionTag"];

/// The lock cells with no place in the file that are lost whatever the others say.
const OTHER_LOCKS: [&str; 16] = [
    "LockBegin",
    "LockEnd",
    "LockCrop",
    "LockFormat",
    "LockGroup",
    "LockCustProp",
    "LockVtxEdit",
    "LockCalcWH",
    "LockFromGroupFormat",
    "LockThemeColors",
    "LockThemeEffects",
    "LockThemeConnectors",
    "LockThemeFonts",
    "LockThemeIndex",
    "LockReplace",
    "LockVariation",
];

impl Mapper<'_, '_> {
    /// The losses a shape is counted for, whatever it is.
    pub(super) fn count_losses(&mut self, sheet: &SheetRef, shape: &Shape) {
        // Whose rows and cells count: the shape's own alone when it goes back by its library name, else what it shows, its master's too.
        let own = drawn_as_master(self.reader, sheet, shape).is_some().then_some(shape);
        if self.has_behaviour(sheet, own) {
            self.count("drawio_write_behaviour_dropped", shape);
        }
        if other_locks(self, sheet, own) {
            self.count("drawio_write_lock_dropped", shape);
        }
        let structure = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
        let kind = self.reader.resolver().resolve(sheet, &structure).and_then(|found| self.reader.worked().text_of(sheet, &structure, &found));
        if kind.is_some_and(|t| matches!(t.trim(), "Container" | "List")) {
            self.count("drawio_write_container_flattened", shape);
        }
    }

    fn has_behaviour(&self, sheet: &SheetRef, own: Option<&Shape>) -> bool {
        if let Some(shape) = own {
            return own_behaviour(shape);
        }
        // The handle of the width of a wide arrow is no loss: the file holds the width, and an open brings the handle again.
        let is_told = |name: &str, row: &RowKey| name == "Control" && *row == RowKey::name(WIDTH_ROW) && block_of(self.reader, sheet).is_some();
        let rows = |name: &str| match self.reader.resolver().effective_rows_within(sheet, &SectionKey::new(name, None), 1) {
            Some(Ok(rows)) => rows.iter().any(|row| !is_told(name, &row.key)),
            Some(Err(_)) => true,
            None => false,
        };
        BEHAVIOUR_SECTIONS.iter().any(|name| rows(name)) || double_click_is_its_own(self.reader, sheet)
    }
}

/// Whether a cell is the shape's own, and not one its master gives it.
fn is_own(cell: &Cell) -> bool {
    cell.origin() == Origin::Local
}

/// Whether the shape's own sheet holds behaviour: a row with a cell of its own, or a double click of its own.
fn own_behaviour(shape: &Shape) -> bool {
    let mut sections = shape.sheet.sections.iter().filter(|section| BEHAVIOUR_SECTIONS.contains(&section.name.as_str()));
    let own_row = |row: &diacraft_doc::Row| !row.del && row.cells.values().any(is_own);
    if sections.any(|section| section.rows.iter().any(|row| own_row(row))) {
        return true;
    }
    shape.sheet.cells.get("EventDblClick").is_some_and(|cell| is_own(cell) && does_its_own(&cell.formula))
}

/// Locks that the file has no place for, any of which is set; for a shape of which only its own count (`own`), any of its own.
fn other_locks(mapper: &Mapper<'_, '_>, sheet: &SheetRef, own: Option<&Shape>) -> bool {
    let locked = |name: &str| mapper.n(sheet, name) != 0.0;
    let mine = |name: &str| own.is_none_or(|shape| shape.sheet.cells.get(name).is_some_and(is_own));
    let whole = LOCK_CELLS.iter().all(|name| locked(name));
    let halves = |a: &str, b: &str| locked(a) != locked(b) && (mine(a) || mine(b));
    let half = !whole && (halves("LockMoveX", "LockMoveY") || halves("LockWidth", "LockHeight") || locked("LockSelect") && mine("LockSelect"));
    half || OTHER_LOCKS.iter().any(|name| locked(name) && mine(name))
}

/// Whether the shape's double click does something of its own: a formula that is not the default's call.
fn double_click_is_its_own(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let found = reader.resolver().resolve(sheet, &CellAddr::direct("EventDblClick"));
    found.and_then(|found| found.formula.cell).is_some_and(|cell| does_its_own(&cell.formula))
}

/// Whether a `EventDblClick` formula does something that is not the default's call.
fn does_its_own(formula: &FormulaSlot) -> bool {
    let FormulaSlot::Local(formula) = formula else { return false };
    match &formula.ast {
        Ok(diacraft_formula::Expr::Call(call)) => !["OPENTEXTWIN", "_OPENTEXTWIN", "DEFAULTEVENT"].iter().any(|name| call.is(name)),
        Ok(diacraft_formula::Expr::Number(_)) => false,
        _ => true,
    }
}
