//! **The item that says which cells of a shape's frame have their formulas from its master**, made for a new shape and made again for a shape of the file.
//!
//! The data of a shape is worked out as that of one that carries the formulas itself: a cell of its frame that inherits is among its `cells` until the data is written, and the place of its pin has the
//! master's formula, because the reader works the pin out by it. [`FrameOfMaster::put`] then says all of them by the item. So one judgement of what the markup gives back stands for both.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, FormulaSlot, Shape, Sheet, Value};

use super::as_master::MasterOutlines;
use super::turn_cells_on_page;
use crate::ext::fingerprint::{Fp, Key};
use crate::ext::frame_as_master::{FrameAsMaster, FrameCell, HeldCell, NamedCells, is_a_formula};
use crate::ext::names::Gone;
use crate::ext::payload::{MOST_ITEM_BYTES, Tier2};
use crate::write::elements::own::PageTurn;
use crate::write::markup::lengths;

/// The cells of the frame of a shape that have their formulas from the shape of a master that it stands for: one or more.
#[derive(Clone, Debug)]
pub(crate) struct FrameOfMaster {
    master: Arc<Shape>,
    stamp: Fp,
    cells: NamedCells,
}

impl FrameOfMaster {
    /// Those of a shape with the sheet `sheet`, which stands for `master`. `None` where there is none, and for a shape with two ends, which carries its formulas.
    pub(crate) fn of(sheet: &Sheet, master: &Arc<Shape>, outlines: &mut MasterOutlines) -> Option<FrameOfMaster> {
        outlines.steps = outlines.steps.saturating_add(FrameCell::ALL.len());
        if sheet.cell("BeginX").is_some() {
            return None;
        }
        let theirs = |cell: &FrameCell| {
            let (own, master) = (sheet.cells.get(cell.name()), master.sheet.cells.get(cell.name()));
            // A turn has the master's unit when it is read again, so one with another unit is carried.
            own.zip(master).is_some_and(|(own, master)| inherits(own) && is_a_formula(master) && (!cell.is_a_turn() || own.unit == master.unit))
        };
        let cells = FrameCell::ALL.into_iter().filter(theirs).fold(NamedCells::default(), |cells, cell| cells.then(cell).unwrap_or(cells));
        if cells == NamedCells::default() {
            return None;
        }
        Some(FrameOfMaster { stamp: outlines.frame_stamp(master), master: Arc::clone(master), cells })
    }

    /// `shape` as the reader judges it: with the master's formula itself for the place of its pin. `None` where the shape has no place of its pin from there.
    pub(crate) fn judged(&self, shape: &Shape) -> Option<Shape> {
        let places: Vec<FrameCell> = FrameCell::ALL.into_iter().filter(|cell| cell.side().is_some() && self.cells.holds(*cell)).collect();
        if places.is_empty() {
            return None;
        }
        let mut judged = shape.clone();
        let cells = &mut Arc::make_mut(&mut judged.sheet).cells;
        for cell in places {
            if let (Some(own), Some(master)) = (cells.get_mut(cell.name()), self.master.sheet.cells.get(cell.name())) {
                own.formula = master.formula.clone();
            }
        }
        Some(judged)
    }

    /// Makes the place of the pin inherit again in `t`, the data of the shape that [`Self::judged`] gave.
    pub(crate) fn inherit(&self, t: &mut Tier2) {
        for cell in FrameCell::ALL.into_iter().filter(|cell| cell.side().is_some() && self.cells.holds(*cell)) {
            if let Some(held) = t.cells.get_mut(cell.name()) {
                held.formula = FormulaSlot::Inherit;
            }
        }
    }

    /// Whether the reader gives the cell without the item: the middle of the shape, by the very formula that it gives the place of a pin.
    fn is_the_markups(&self, sheet: &Sheet, cell: FrameCell) -> bool {
        let Some(side) = cell.side() else { return false };
        let formula = self.master.sheet.cells.get(cell.name()).and_then(|master| master.formula.text());
        formula.and_then(|text| text.strip_prefix(side.name())) == Some("*0.5") && is_middle(sheet, cell, side)
    }

    /// Says by the item what `t`, the data of a shape with the sheet `sheet`, carries of these cells, and with them each that the reader gives without it. Nothing changes where `t` carries none of them, or
    /// where one has a value that the item has no form for. `turn` is the turn and the flips of the groups round the shape, for a turn is said as the page shows it, and `was` is the item that the
    /// file has: a value that is still the same length keeps its text.
    pub(crate) fn put(&self, t: &mut Tier2, sheet: &Sheet, turn: PageTurn, was: Option<&FrameAsMaster>) {
        let named = || FrameCell::ALL.into_iter().filter(|cell| self.cells.holds(*cell));
        let is_theirs = |cell: &FrameCell| t.cells.get(cell.name()).is_some_and(|held| held.formula == FormulaSlot::Inherit);
        if !named().any(|cell| is_theirs(&cell)) {
            return;
        }
        let mut shown: Cells = named().filter_map(|cell| Some((CellName::new(cell.name()), sheet.cells.get(cell.name())?.clone()))).collect();
        turn_cells_on_page(&mut shown, turn);
        // (One that the data carries as the shape's own, as an edit may say it, is no cell of the item.)
        let of_the_item: Vec<FrameCell> = named().filter(|cell| is_theirs(cell) || !t.cells.contains_key(cell.name())).collect();
        let cells = of_the_item.iter().map(|cell| HeldCell { cell: *cell, value: value_text(&shown, *cell, was) }).collect();
        let item = FrameAsMaster { stamp: self.stamp, cells };
        if item.text().is_none_or(|text| text.len() > MOST_ITEM_BYTES) {
            return;
        }
        for cell in of_the_item {
            t.cells.remove(cell.name());
        }
        t.frame_as_master = Some(item);
    }
}

/// Opens the item of `t`, the data that the file has of a shape, for an edit: each cell that it names, and each that the shape has from its master now, is among those that follow the drawing. Gives the
/// item back. `now` are the cells that the shape has from its master now, `sheet` is its sheet, and `stale` what the read left out.
pub(crate) fn open(t: &mut Tier2, now: Option<&FrameOfMaster>, sheet: &Sheet, stale: &[Key]) -> Option<FrameAsMaster> {
    let was = t.frame_as_master.take();
    for cell in FrameCell::ALL {
        let named = was.as_ref().is_some_and(|item| item.named().holds(cell));
        let theirs = now.is_some_and(|now| now.cells.holds(cell));
        let left_out = || stale.iter().any(|key| matches!(key, Key::Cell(name) if name == cell.name()));
        if theirs && now.is_some_and(|now| now.is_the_markups(sheet, cell)) || !theirs && (!named || left_out()) {
            continue;
        }
        t.cells.entry(CellName::new(cell.name())).or_default();
        t.gone.retain(|gone| !matches!(gone, Gone::Cell(name) if name == cell.name()));
    }
    was
}

/// Whether a cell of the frame has its formula from the master in one of the two sheets of a shape and not in the other, or has it in both and shows another value: what the item says of it is not so any
/// more.
pub(crate) fn is_moved(was: &Sheet, now: &Sheet) -> bool {
    FrameCell::ALL.into_iter().any(|cell| {
        let (a, b) = (was.cells.get(cell.name()), now.cells.get(cell.name()));
        match (a.filter(|held| held.formula == FormulaSlot::Inherit), b.filter(|held| held.formula == FormulaSlot::Inherit)) {
            (Some(a), Some(b)) => !is_one_value(a.value.as_ref(), b.value.as_ref()),
            (None, None) => false,
            // The reader of the markup gives the middle its formula, which a shape may have from its master as well.
            (None, Some(_)) => !is_the_readers(a, was, now, cell),
            (Some(_), None) => !is_the_readers(b, now, was, cell),
        }
    })
}

/// Whether the shape has a turn or a flip from its master.
pub(crate) fn has_its_masters_turn(sheet: &Sheet) -> bool {
    let from_the_master = |cell: &FrameCell| cell.is_a_turn() && sheet.cells.get(cell.name()).is_some_and(inherits);
    FrameCell::ALL.iter().any(from_the_master)
}

/// Whether `held` of the sheet `sheet` is the middle by the formula of the reader, and the cell is the middle in the sheet `other` too.
fn is_the_readers(held: Option<&Cell>, sheet: &Sheet, other: &Sheet, cell: FrameCell) -> bool {
    let Some(side) = cell.side() else { return false };
    let by_the_reader = held.and_then(|held| held.formula.text()).and_then(|text| text.strip_prefix(side.name())) == Some("*0.5");
    by_the_reader && is_middle(sheet, cell, side) && is_middle(other, cell, side)
}

/// Whether the place `cell` of the pin is the middle of `side`.
fn is_middle(sheet: &Sheet, cell: FrameCell, side: FrameCell) -> bool {
    let number = |cell: FrameCell| sheet.cells.get(cell.name()).and_then(|held| held.value.as_ref()?.number());
    number(cell).zip(number(side)).is_some_and(|(place, size)| lengths::same(place, size / 2.0))
}

/// Whether the cell inherits, and has a value and a unit and nothing else.
fn inherits(cell: &Cell) -> bool {
    cell.formula == FormulaSlot::Inherit && cell.error.is_none() && cell.extra.is_none() && cell.raw.is_empty()
}

/// Whether two values are one to a save: the same text, or numbers that are one length.
fn is_one_value(a: Option<&Value>, b: Option<&Value>) -> bool {
    a == b || a.and_then(Value::number).zip(b.and_then(Value::number)).is_some_and(|(a, b)| lengths::same(a, b))
}

/// The text of the value that `shown` gives the cell: a number in the digits that tell one length from another. `None` for no value.
fn value_text(shown: &Cells, cell: FrameCell, was: Option<&FrameAsMaster>) -> Option<String> {
    let value = shown.get(cell.name())?.value.as_ref()?;
    let before = was.and_then(|was| was.value(cell)).map(Value::from_text);
    if let Some(before) = before.filter(|before| is_one_value(Some(before), Some(value))) {
        return Some(before.text().to_owned());
    }
    let rounded = value.number().filter(|number| number.is_finite()).and_then(|number| Value::from_number(lengths::rounded(number)));
    Some(rounded.as_ref().unwrap_or(value).text().to_owned())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/native/frame_of_master/tests.rs"]
mod tests;
