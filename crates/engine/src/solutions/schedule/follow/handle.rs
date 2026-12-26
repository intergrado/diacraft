//! The handle by which a person moves the words of a milestone or of a today marker, and the choice of the menu that says who places them: a drag of the handle chooses Manual, and
//! Automatic takes the words back to where a drop puts them.

use diacraft_doc::{CellAddr, CellEdit, Document, FormulaSlot, RowKey, SectionKey, Shape, SheetRef, Value};

use super::Led;
use super::dragged::write;
use super::step::takes_a_number;
use super::words::Worded;
use crate::draw::{Problem, Reader};
use crate::schedule::parts::{held_number, user};

/// The row that holds the choice: 0 for Automatic.
const CHOICE: &str = "CaptionManual";

/// The items of the menu that choose, each with what its tick is once a person moved the words.
const ITEMS: [(&str, &str); 2] = [("AutomaticCaptionPosition", "0"), ("ManualCaptionPosition", "1")];

/// The section of the handles, as a drawing holds it.
const HANDLES: &str = "Control";

/// A place that a shape gives a handle itself: the row, the axis and the formula or the number.
type Place = (RowKey, &'static str, String);

/// Keeps the choice and the handle of each of `changed` in step. A shape that has no such choice is left.
pub(super) fn follow(after: &mut Document, before: &Document, page: u32, changed: &[Led<Worded>]) -> Result<(), Problem> {
    let (mut writes, mut ids) = (Vec::new(), Vec::new());
    {
        let (was, is) = (Reader::new(before), Reader::new(after));
        for led in changed {
            let sheet = SheetRef::Shape(led.is.clone());
            let is_manual = |reader: &Reader<'_>, sheet: &SheetRef| held_number(reader, sheet, &user(CHOICE)).map(|choice| choice != 0.0);
            let (Some(was_manual), Some(false)) = (is_manual(&was, &SheetRef::Shape(led.was.clone())), is_manual(&is, &sheet)) else { continue };
            let (Some(old), Some(new)) = (before.shape(&led.was), after.shape(&led.is)) else { continue };
            let (stood, stands) = (own_places(old), own_places(new));
            let count = writes.len();
            if was_manual {
                writes.extend(
                    stands.into_iter().map(|(row, axis, _)| (sheet.clone(), CellAddr::in_row(HANDLES, None, row, axis), CellEdit::ClearFormula)),
                );
            } else if stands.iter().any(|place| !stood.contains(place)) && takes_a_number(&is, &sheet, &user(CHOICE)) {
                writes.push((sheet.clone(), user(CHOICE), CellEdit::Value(Value::from_text("1"))));
                writes.extend(ticks(&is, &sheet));
            }
            if writes.len() > count {
                ids.push(led.id);
            }
        }
    }
    write(after, page, writes, ids)
}

/// The places that `shape` gives its handles itself and that no `GUARD` holds. One that it inherits is where a drop puts it.
fn own_places(shape: &Shape) -> Vec<Place> {
    let Some(section) = shape.sheet.section(&SectionKey::new(HANDLES, None)) else { return Vec::new() };
    let mut found = Vec::new();
    for row in section.rows.iter() {
        let Some(key) = row.key(HANDLES) else { continue };
        for axis in ["X", "Y"] {
            let Some(cell) = row.cells.get(axis).filter(|cell| !cell.is_guarded()) else { continue };
            let place = match &cell.formula {
                FormulaSlot::Local(formula) => Some(formula.source.to_string()),
                FormulaSlot::Absent => cell.value.as_ref().map(|value| value.text().to_owned()),
                _ => None,
            };
            found.extend(place.map(|place| (key.clone(), axis, place)));
        }
    }
    found
}

/// The writes that tick Manual and take the tick off Automatic, for the items that hold a tick and no formula for it.
fn ticks(reader: &Reader<'_>, sheet: &SheetRef) -> Vec<(SheetRef, CellAddr, CellEdit)> {
    let of = |item: &str| CellAddr::in_row("Actions", None, RowKey::name(item), "Checked");
    let has_tick =
        |addr: &CellAddr| reader.resolver().resolve(sheet, addr).and_then(|found| found.value.cell).is_some_and(|cell| cell.formula.text().is_none());
    ITEMS
        .iter()
        .map(|(item, tick)| (of(item), tick))
        .filter(|(addr, _)| has_tick(addr))
        .map(|(addr, tick)| (sheet.clone(), addr, CellEdit::Value(Value::from_text(tick))))
        .collect()
}
