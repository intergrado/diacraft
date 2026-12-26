//! A number as a constant of BPSim.

use diacraft_sim::TimeUnit;

use super::Why;
use crate::schema::{FLOATING, NUMERIC};
use crate::tree::Element;
use crate::{number, unit};

/// The number `el` holds.
///
/// # Errors
/// `el` is another kind of a value, or what it holds is no number.
pub(super) fn read(el: &Element) -> Result<f64, Why> {
    if !el.is(NUMERIC) && !el.is(FLOATING) {
        return Err(Why::Kind);
    }
    el.attr("value").and_then(number::read).ok_or(Why::Number)
}

/// `value` as an element, a whole number as a `NumericParameter` and any other as a `FloatingParameter`.
pub(crate) fn write(prefix: &str, value: f64, timed: Option<TimeUnit>) -> Element {
    let local = if number::is_whole(value) { NUMERIC } else { FLOATING };
    let text = number::write(value);
    let mut attrs = vec![("value", text.as_str())];
    attrs.extend(timed.map(|timed| ("timeUnit", unit::write(timed))));
    Element::new(prefix, local, &attrs)
}
