//! A time as BPSim writes it: a constant with a unit, a duration or a distribution.

use diacraft_sim::{Distribution, Span, TimeUnit, Timing};

use super::{Why, constant, distribution};
use crate::error::Problem;
use crate::schema::DURATION;
use crate::tree::Element;
use crate::{duration, unit};

/// The rule `timing` breaks.
pub(super) fn fault(timing: &Timing) -> Option<Problem> {
    timing.fault().map(|fault| if matches!(timing.draw, Distribution::Constant(_)) { Problem::Time } else { Problem::Distribution(fault) })
}

/// The time `el` holds, in its own unit or in `base`.
pub(super) fn read(el: &Element, base: TimeUnit) -> Result<Timing, Why> {
    match distribution::read(el, base)? {
        Some(timing) => Ok(timing),
        None => span(el, base).map(|span| Timing { draw: Distribution::Constant(span.value), unit: span.unit }),
    }
}

/// The constant time `el` holds, in its own unit or in `base`.
///
/// # Errors
/// `el` holds another kind of a value, no number or no time, or names a unit that is none.
pub(crate) fn span(el: &Element, base: TimeUnit) -> Result<Span, Why> {
    if el.is(DURATION) {
        return el.attr("value").and_then(duration::read).ok_or(Why::Refused(Problem::Time));
    }
    let span = Span { value: constant::read(el)?, unit: unit_of(el, base)? };
    if span.fault().is_none() { Ok(span) } else { Err(Why::Refused(Problem::Time)) }
}

/// The unit `el` names, `base` when it names none.
pub(super) fn unit_of(el: &Element, base: TimeUnit) -> Result<TimeUnit, Why> {
    el.attr("timeUnit").map_or(Ok(base), |word| unit::read(word).ok_or(Why::Unit))
}

/// `timing` as an element, its unit always with it.
pub(super) fn write(prefix: &str, timing: &Timing) -> Element {
    match &timing.draw {
        Distribution::Constant(value) => constant::write(prefix, *value, Some(timing.unit)),
        draw => distribution::write(prefix, draw, timing.unit),
    }
}
