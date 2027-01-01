//! A gradient that a shape shows and its own cells do not say: a fill pattern of 25 to 40, the rows of its master, its style or its theme, and rows of its own that leave a colour or a place out.
//!
//! The style names the gradient as it is shown, and **the cells of the shape stay as they are**: DiaCraft's data carries the ones the markup says otherwise and takes out the ones it adds.

use diacraft_doc::{Cell, Sheet, Value};

use super::fx::{Fill, GradientKey, Stands, fill_of, fill_shown};
use super::stylemap::{GRAPHIC, Op, Val};
use crate::ext::native::Display;
use crate::read::values::names::Ns;
use crate::write::styling::shown_looks::ShownGradient;

/// The switch of a gradient, which the reader gives a shape whose style names one.
pub(crate) const SWITCH: &str = "FillGradientEnabled";

/// The gradient `shown` as a display form for the shape of `sheet` as it `stands`, `None` for a shape that shows none and for one whose own cells say theirs.
pub(crate) fn followed(sheet: &Sheet, shown: Option<&ShownGradient>, stands: Stands) -> Option<Fill> {
    let shown = shown?;
    if fill_of(sheet).is_some_and(|fill| fill.is_gradient()) { None } else { fill_shown(sheet, shown, stands) }
}

/// Whether the cells of `own` switch a gradient on.
pub(crate) fn is_switched_on(own: &Sheet) -> bool {
    own.cells.get(SWITCH).and_then(|c| c.value.as_ref()?.number()) == Some(1.0)
}

/// After a style is made with the gradient [`followed`] gave: has the switch and the pattern the markup gives said to be another than the shape's. Nothing where the style holds another program's fill.
pub(crate) fn unsay(own: &Sheet, ops: &[Op], names: &mut Vec<&'static str>, display: &mut Display) {
    let name = ops.iter().rev().find(|o| o.prop == GRAPHIC && o.ns == Ns::Draw && o.local == "fill-gradient-name").map(|o| &o.val);
    if !matches!(name, Some(Val::Text(name)) if GradientKey::of_name(name).is_some()) {
        return;
    }
    if !(is_switched_on(own) && names.contains(&SWITCH)) {
        names.retain(|n| *n != SWITCH);
        display.adds.push(SWITCH);
        display.native.push((SWITCH, Some(Cell::constant(Value::from_text("1")))));
    }
    if !own.cells.contains_key("FillPattern") {
        display.adds.push("FillPattern");
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/gradient/tests.rs"]
mod tests;
