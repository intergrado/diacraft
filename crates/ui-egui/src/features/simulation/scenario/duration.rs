//! A duration or a warm-up as the card of a scenario's settings holds it: a number as typed, and its unit.

use diacraft_i18n::tl;
use serde_json::{Value, json};

use crate::dialogs::page_setup::number_text;
use crate::panes::measure::read_number;

/// The units of time of a scenario, by the words of the commands.
pub(super) const UNITS: [&str; 6] = ["year", "day", "hour", "min", "s", "ms"];

/// A time in two boxes. An empty number is no time.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct DurationDraft {
    pub number: String,
    pub unit: &'static str,
}

impl DurationDraft {
    /// The time that `said` holds, `{constant, unit}` or null for none, with `otherwise` as the unit of none.
    pub(super) fn of(said: &Value, otherwise: &'static str) -> DurationDraft {
        let unit = said["unit"].as_str().and_then(unit_word).unwrap_or(otherwise);
        let number = said["constant"].as_f64().map(number_text).unwrap_or_default();
        DurationDraft { number, unit }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.number.trim().is_empty()
    }

    /// The number, when the box holds one from 0 up.
    pub(super) fn constant(&self) -> Option<f64> {
        read_number(&self.number).filter(|number| *number >= 0.0)
    }

    /// How many seconds it is. A year has 365 days.
    pub(super) fn seconds(&self) -> Option<f64> {
        let each = match self.unit {
            "year" => 31_536_000.0,
            "day" => 86_400.0,
            "hour" => 3_600.0,
            "min" => 60.0,
            "s" => 1.0,
            _ => 0.001,
        };
        self.constant().map(|number| number * each)
    }

    /// What `simulation.scenario_set` takes: null for no time, else the number and the unit.
    pub(super) fn param(&self) -> Value {
        self.constant().map_or(Value::Null, |constant| json!({"constant": constant, "unit": self.unit}))
    }
}

/// What the list of units shows for the unit of time that `word` names.
pub(super) fn unit_name(word: &str) -> &str {
    match word {
        // i18n: A unit of time, in the list of the units of the times of a simulation.
        "year" => tl!("Years"),
        // i18n: A unit of time, in the list of the units of the times of a simulation.
        "day" => tl!("Days"),
        // i18n: A unit of time, in the list of the units of the times of a simulation.
        "hour" => tl!("Hours"),
        // i18n: A unit of time, in the list of the units of the times of a simulation.
        "min" => tl!("Minutes"),
        // i18n: A unit of time, in the list of the units of the times of a simulation.
        "s" => tl!("Seconds"),
        // i18n: A unit of time, in the list of the units of the times of a simulation.
        "ms" => tl!("Milliseconds"),
        other => other,
    }
}

/// The unit of time that `word` names.
pub(super) fn unit_word(word: &str) -> Option<&'static str> {
    UNITS.into_iter().find(|unit| *unit == word)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/scenario/duration/tests.rs"]
mod tests;
