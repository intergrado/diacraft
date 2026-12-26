//! A gradient that DiaCraft's data says of a shape whose markup names none any more.

use diacraft_doc::{Cell, Sheet, Value};

use super::{Natives, number};
use crate::ext::fingerprint::{Fp, Key, cell_fp};
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;

/// The switch of a gradient.
const SWITCH: &str = "FillGradientEnabled";

/// The pattern of a fill.
const PATTERN: &str = "FillPattern";

/// The cells to take out of what a style carries of a gradient its cells do not say (`write::styling::gradient`) once another program gave the shape another fill: the pattern that is the gradient, of
/// 25 to 40 or the master's, and the switch said to be gone, so that the fill of the markup (`native`) stands. **A switch of 0 speaks of a gradient only where its fingerprint is that of a 1**: beside a
/// pattern of which the save made no gradient it is the plain fill's own. **A switch that is gone speaks of one unless its fingerprint is another**: that of a plain fill says that the shape takes the 0
/// of its master (`native::restore_inherited`).
pub(super) fn stale_gradient(t: &Tier2, native: &Sheet) -> Vec<&'static str> {
    let is_gone = |cell: &str| t.gone.iter().any(|g| matches!(g, Gone::Cell(name) if name == cell));
    let stamped = t.fps.get(&Key::Cell(SWITCH.to_owned()).attr()).map(|fp| *fp == of_gradient());
    let gone = is_gone(SWITCH) && stamped != Some(false);
    let off = number(t.cells.get(SWITCH)) == Some(0.0) && stamped == Some(true);
    if !(gone || off) || number(native.cells.get(SWITCH)).is_some_and(|n| n != 0.0) {
        return Vec::new();
    }
    let pattern = is_gone(PATTERN) || number(t.cells.get(PATTERN)).is_some_and(|p| (25.0..=40.0).contains(&p));
    [(pattern, PATTERN), (gone, SWITCH)].into_iter().filter_map(|(is, name)| is.then_some(name)).collect()
}

/// Whether the shape shows a gradient by its own style or by one above it, where a read makes no switch of the shape's own. A shape with a switch in its data, or with one said to be gone, has it in `natives`.
pub(super) fn shows_gradient(natives: &Natives) -> bool {
    natives.cells.get(SWITCH).is_some_and(|said| said.is_shown(switch_of_gradient()))
}

/// The fingerprint of the switch that the markup of a gradient gives.
fn of_gradient() -> String {
    switch_of_gradient().text()
}

fn switch_of_gradient() -> Fp {
    cell_fp(SWITCH, Some(&Cell::constant(Value::from_text("1"))))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/stale_gradient/tests.rs"]
mod tests;
