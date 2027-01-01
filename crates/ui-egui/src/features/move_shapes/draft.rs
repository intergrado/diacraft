//! What the fields hold.

use diacraft_engine::lengths::short_name;
use diacraft_units::Unit;

use crate::panes::measure::{length_text, regional};

/// What the fields hold.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Draft {
    /// Distance/Angle, else Horizontal/Vertical.
    pub(super) polar: bool,
    pub(super) x: String,
    pub(super) y: String,
    pub(super) distance: String,
    pub(super) angle: String,
    pub(super) duplicate: bool,
}

impl Draft {
    /// What the dialog opens with for a box `width` by `height` drawing inches, written in `unit`: the width across and the height up, and the same offset as a distance and an angle.
    /// `polar` is the Direction it opens on.
    pub(super) fn starting(polar: bool, unit: Unit, width: f64, height: f64) -> Self {
        Self {
            polar,
            x: length_text(width, unit),
            y: length_text(height, unit),
            distance: long_length_text(width.hypot(height), unit),
            angle: format!("{} deg", five_places(height.atan2(width).to_degrees())),
            duplicate: false,
        }
    }
}

/// A number to five places with no trailing zeros: the derived values of the offer, which four places would cut short.
fn five_places(n: f64) -> String {
    regional(format!("{n:.5}").trim_end_matches('0').trim_end_matches('.'))
}

/// A length in inches in `unit` to five places, as `length_text` shows it to four.
fn long_length_text(inches: f64, unit: Unit) -> String {
    if unit == Unit::FeetInches {
        return length_text(inches, unit);
    }
    let value = five_places(unit.from_internal(inches));
    let name = short_name(unit);
    if name.is_empty() { value } else { format!("{value} {name}") }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/move_shapes/draft/tests.rs"]
mod tests;
