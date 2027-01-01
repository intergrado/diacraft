//! The sideways offset of an item in the member that draws it: the `User` row that holds how far it goes, and the local pin that
//! moves the member by it, so that the pin across stays at the item's place.
//!
//! The formula of the local pin is ours: half the member's width, less the row where the item's setting says `Right`, and more where it says `Left`. The amount of a file that is neither of
//! the two is the item's own and stays; either of those two goes by the units of the page the member is drawn on.

use diacraft_doc::{Cell, FormulaSlot, RowKey, SectionKey, Shape, Value};

use super::super::build::formula;
use super::super::definition::Item;
use super::super::{saved, settings, user_amount};
use super::gap::plus;
use crate::draw::Problem;
use crate::stencil::{Units, number_text};

/// The `User` row of a member and of its style's master that holds how far an offset moves the item, in inches of paper.
const AMOUNT_ROW: &str = "CalloutOffset";
/// The formula of a local pin in the middle of a member.
const MIDDLE: &str = "Width*0.5";
/// The furthest the amount of a file moves its item, in inches of paper: as far as the widest callout is wide.
const FURTHEST: f64 = 20.0;
/// How far apart two lengths may be and be the same, in drawing units.
const SAME: f64 = 1.0e-6;

/// The local pin across a member's place is told with: none, which stands for its middle, where the member holds the amount of its offset, as its local pin then says how far it is moved.
pub(in crate::draw::data_graphic) fn local_pin(member: &Shape) -> Option<&'static str> {
    user_amount(member, AMOUNT_ROW).is_none().then_some("LocPinX")
}

/// The amount a member holds that is its item's own: a length a file gives it, from 0 to [`FURTHEST`], that is neither of the two that go by the units of the page.
pub(in crate::draw::data_graphic) fn own_amount(member: &Shape) -> Option<f64> {
    let said = user_amount(member, AMOUNT_ROW).filter(|said| (0.0..=FURTHEST).contains(said))?;
    let by_units = [Units::Us, Units::Metric].into_iter().any(|units| (said - settings::offset_amount(units)).abs() < SAME);
    (!by_units).then_some(said)
}

/// Gives the member that draws `item` its offset: the row with `amount`, in inches of paper of `per_inch` drawing units each, and the local pin that reads it and the item's setting. The
/// setting is a row of the member or of `master`, the shape of its style's master; without one the local pin is the middle. A style that has no such setting is left as it is.
pub(in crate::draw::data_graphic) fn put(member: &mut Shape, master: Option<&Shape>, item: &Item, amount: f64, per_inch: f64) -> Result<(), Problem> {
    let Some(setting) = settings::sideways(item) else { return Ok(()) };
    let half = saved::number_of(member, "Width").unwrap_or(0.0) * 0.5;
    if !(has_row(member, setting.row) || master.is_some_and(|top| has_row(top, setting.row))) {
        return saved::set_cell(member, "LocPinX", formula(MIDDLE.to_owned(), half, "IN"));
    }
    saved::set_user(member, AMOUNT_ROW, Cell::constant(Value::from_text(&amount.to_string())).with_unit("IN"))?;
    let scale = if per_inch == 1.0 { String::new() } else { format!("*{}", number_text(per_inch)) };
    let says = |word: &str| format!("STRSAME(Prop.{},\"{word}\",1)", setting.row);
    let text = format!("{MIDDLE}-User.{AMOUNT_ROW}{scale}*IF({},1,IF({},-1,0))", says("Right"), says("Left"));
    saved::set_cell(member, "LocPinX", formula(text, half - amount * per_inch * settings::callout_way(item), "IN"))
}

/// The pin across `pin` that a person gave the member of `was`, less the offset it holds. A member with no amount and its local pin in its middle has its offset, of `step` drawing units, in
/// its pin; the member it is drawn again as has it in its local pin, and stands where the person put it.
pub(in crate::draw::data_graphic) fn without(member: &Shape, was: &Item, step: f64, pin: &Cell) -> Cell {
    let by = step * settings::callout_way(was);
    let middle =
        saved::number_of(member, "LocPinX").zip(saved::number_of(member, "Width")).is_some_and(|(local, width)| (local - width * 0.5).abs() < SAME);
    let Some(at) = pin.value.as_ref().and_then(|v| v.number()).filter(|_| by != 0.0 && middle && local_pin(member).is_some()) else {
        return pin.clone();
    };
    match &pin.formula {
        FormulaSlot::Local(held) => formula(format!("({}){}", held.source, plus(-by)), at - by, "IN"),
        _ => saved::inches(at - by),
    }
}

/// Whether the Shape Data of `shape` has the row `row`.
fn has_row(shape: &Shape, row: &str) -> bool {
    shape.sheet.section(&SectionKey::new("Property", None)).and_then(|s| s.row(&RowKey::name(row))).is_some_and(|r| !r.del)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/place/offset/tests.rs"]
mod tests;
