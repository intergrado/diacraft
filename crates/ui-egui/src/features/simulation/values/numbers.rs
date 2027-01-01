//! The numbers of the pane in the person's own format: shown with the person's decimal sign and read with it, and with the point, as every box of the window
//! reads them. The pane reads the marks of thousands too, where they stand as the region sets them. What is stored is always XML's.

use std::sync::Arc;

use diacraft_i18n::Format;

use crate::app::DiacraftApp;
use crate::window::i18n::numbers::{person, regional};

/// The most decimals that a number is shown with.
const MOST_DECIMALS: usize = 6;

/// How the person writes numbers, read once and kept.
pub(in crate::features::simulation) type Numbers = Option<Arc<Format>>;

impl DiacraftApp {
    /// The person's way with numbers.
    pub(super) fn simulation_numbers(&mut self) -> Arc<Format> {
        Arc::clone(self.ui.simulation.numbers.get_or_insert_with(person))
    }
}

/// `value` as a person reads it: with no grouping and no more decimals than it has, at most six.
pub(super) fn show(format: &Format, value: f64) -> String {
    let decimals = (0..MOST_DECIMALS).find(|&decimals| {
        let scale = 10_f64.powi(i32::try_from(decimals).unwrap_or(0));
        ((value * scale).round() / scale - value).abs() <= value.abs().max(1.0) * 1e-12
    });
    format.number_ungrouped(value, decimals.unwrap_or(MOST_DECIMALS))
}

/// The number that `text` holds in the person's format, with a percent sign at its end left out.
pub(super) fn read(format: &Format, text: &str) -> Option<f64> {
    let text = text.trim();
    let text = text.strip_suffix('%').map_or(text, str::trim_end);
    // A single point is a decimal mark where the comma is the person's: `1.234` is no thousand.
    format.parse(&regional(text)).ok().filter(|number| number.is_finite())
}

/// `number`, which is whole and from 0 to the largest `u32`, as an integer.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the caller has checked the range, and a cast saturates")]
pub(super) fn whole(number: f64) -> u64 {
    number as u64
}

/// A whole number as JSON writes it, so that a value that must be whole is taken; any other number stays as it is.
pub(super) fn json_of(number: f64) -> serde_json::Value {
    if number.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&number) { serde_json::json!(whole(number)) } else { serde_json::json!(number) }
}
