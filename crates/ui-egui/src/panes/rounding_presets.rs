//! The Rounding presets list of the Format Shape pane's Line section: eight lengths that round the corners of the shapes selected, as
//! lengths **on paper** (a preset of 1/8 in is 1/8 in of paper on any page, whatever the drawing scale), in inches on a page whose ruler is in inches or feet and in millimetres on
//! a metric one. A choice sends `format.shape` with `rounding` in paper inches, the unit `shape.format` takes; the list shows the preset the shapes have and nothing otherwise.

use diacraft_i18n::{context_text, filled, nc_, tl};
use diacraft_units::Unit;
use serde_json::json;

use crate::app::DiacraftApp;
use crate::features::format::Mix;
use crate::panes::format_fx::ChoiceList;
use crate::panes::measure::length_text;
use crate::panes::size_position::MAX_SHAPES;
use crate::window::theme::Tokens;

/// The presets of a page in inches or feet (or any ruler that is not metric).
pub(super) const IMPERIAL: [Preset; 8] = [
    // i18n: The rounding preset that leaves the corners of a shape square.
    Preset { label: nc_!("rounding", "No rounding"), inches: 0.0 },
    Preset { label: nc_!("rounding", "Least rounding"), inches: 0.0625 },
    Preset { label: nc_!("rounding", "Very small rounding"), inches: 0.125 },
    Preset { label: nc_!("rounding", "Small rounding"), inches: 0.1875 },
    Preset { label: nc_!("rounding", "Medium rounding"), inches: 0.25 },
    Preset { label: nc_!("rounding", "Large rounding"), inches: 0.3125 },
    Preset { label: nc_!("rounding", "Very large rounding"), inches: 0.375 },
    Preset { label: nc_!("rounding", "Most rounding"), inches: 0.4375 },
];

/// The presets of a metric page: millimetres, in inches to six places as `shape.format` holds a rounding.
pub(super) const METRIC: [Preset; 8] = [
    // i18n: The rounding preset that leaves the corners of a shape square.
    Preset { label: nc_!("rounding", "No rounding"), inches: 0.0 },
    Preset { label: nc_!("rounding", "Least rounding"), inches: 0.078740 },
    Preset { label: nc_!("rounding", "Very small rounding"), inches: 0.118110 },
    Preset { label: nc_!("rounding", "Small rounding"), inches: 0.157480 },
    Preset { label: nc_!("rounding", "Medium rounding"), inches: 0.196850 },
    Preset { label: nc_!("rounding", "Large rounding"), inches: 0.314961 },
    Preset { label: nc_!("rounding", "Very large rounding"), inches: 0.393701 },
    Preset { label: nc_!("rounding", "Most rounding"), inches: 0.472441 },
];

/// A preset: its words and its length in inches on paper.
pub(super) struct Preset {
    pub label: &'static str,
    pub inches: f64,
}

impl DiacraftApp {
    /// The **Rounding presets** list, above the Rounding size box. It is quiet where the box is: nothing is selected, or more shapes than one command takes.
    pub(super) fn rounding_presets(&mut self, ui: &mut egui::Ui, t: &Tokens, enabled: bool) {
        let enabled = enabled && self.selection().len() <= MAX_SHAPES;
        let Some(page) = self.current_page() else { return };
        let Some(settings) = self.page_settings_now(page) else { return };
        let list = presets_for(settings.ruler_unit);
        // The look holds the rounding in the page's drawing units; a preset is a length on paper.
        let paper = match self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| micro(l.rounding * settings.drawing_scale))) {
            Mix::One(inches) => Some(inches),
            _ => None,
        };
        let shown = paper.and_then(|held| list.iter().find(|p| micro(p.inches) == held)).map(|p| preset_text(p, settings.ruler_unit));
        let items: Vec<(String, serde_json::Value)> =
            list.iter().map(|p| (preset_text(p, settings.ruler_unit), json!({"rounding": p.inches}))).collect();
        self.choice_list(
            ui,
            t,
            ChoiceList {
                label: tl!("Rounding presets"),
                name: "pane.format.line.rounding.presets",
                shown,
                items: &items,
                command: "format.shape",
                enabled,
            },
        );
    }
}

/// The list a page whose ruler is in `unit` offers.
pub(super) fn presets_for(unit: Unit) -> &'static [Preset; 8] {
    if crate::dialogs::operations::is_metric(unit) { &METRIC } else { &IMPERIAL }
}

/// The name of a preset and its length on paper, in the list's unit.
fn preset_text(preset: &Preset, ruler: Unit) -> String {
    let name = context_text("rounding", preset.label);
    let unit = if crate::dialogs::operations::is_metric(ruler) { Unit::Millimetre } else { Unit::Inch };
    // i18n: A rounding preset. {name}: its name ("Medium rounding"); {what}: its length on paper ("0.25 in").
    filled(tl!("{name}, {what}"), &[("name", name), ("what", &length_text(preset.inches, unit))])
}

/// A length on paper in millionths of an inch, as a whole number that compares.
pub(super) fn micro(inches: f64) -> i64 {
    if inches.is_finite() { (inches * 1.0e6).round() as i64 } else { 0 }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/rounding_presets/tests.rs"]
mod tests;
