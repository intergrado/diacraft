//! The values a person gives and a run reads.

mod constant;
mod distribution;
mod name;
mod timing;
mod why;

pub use name::Name;
pub use why::Why;

pub(crate) use timing::span;

use diacraft_sim::{TimeUnit, Timing};

use crate::error::Problem;
use crate::limits::{MAX_ARRIVALS, MAX_COST, MAX_QUANTITY};
use crate::schema::{BOOLEAN, ENUMERATION, EXPRESSION};
use crate::tree::Element;

/// A value, by its name. What an activity needs is no value of one element ([`Needs`](crate::Needs)).
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// How many tokens arrive.
    Arrivals(u32),
    /// The share of the tokens that takes this way, from 0 to 1.
    Probability(f64),
    /// The time from one arrival to the next, or until an event happens.
    Interval(Timing),
    /// How long the work takes.
    Time(Timing),
    /// What each use costs.
    Cost(f64),
    /// How many units of a resource there are.
    Quantity(u32),
    /// What a resource costs for each time unit of the scenario.
    UnitCost(f64),
}

impl Value {
    /// The name of the value.
    pub fn name(&self) -> Name {
        match self {
            Value::Arrivals(_) => Name::Arrivals,
            Value::Probability(_) => Name::Probability,
            Value::Interval(_) => Name::Interval,
            Value::Time(_) => Name::Time,
            Value::Cost(_) => Name::Cost,
            Value::Quantity(_) => Name::Quantity,
            Value::UnitCost(_) => Name::UnitCost,
        }
    }

    /// The first rule the value breaks, `None` for one that a run can take.
    pub fn fault(&self) -> Option<Problem> {
        match self {
            Value::Arrivals(count) => (*count > MAX_ARRIVALS).then_some(Problem::Arrivals),
            Value::Probability(share) => (!(0.0..=1.0).contains(share)).then_some(Problem::Probability),
            Value::Interval(timing) | Value::Time(timing) => timing::fault(timing),
            Value::Cost(cost) | Value::UnitCost(cost) => (!(0.0..=MAX_COST).contains(cost)).then_some(Problem::Cost),
            Value::Quantity(count) => (*count > MAX_QUANTITY).then_some(Problem::Quantity),
        }
    }

    /// The value `name` that `el` holds. A time that names no unit is in `unit`.
    ///
    /// # Errors
    /// Why it is kept unread.
    pub(crate) fn read(name: Name, el: &Element, unit: TimeUnit) -> Result<Value, Why> {
        match el.local() {
            EXPRESSION => return Err(Why::Expression),
            ENUMERATION => return Err(Why::Enumeration),
            _ => {}
        }
        let whole = |most: u32, fault: Problem| -> Result<u32, Why> { crate::number::whole_of(constant::read(el)?, most).ok_or(Why::Refused(fault)) };
        let value = match name {
            Name::Arrivals => Value::Arrivals(whole(MAX_ARRIVALS, Problem::Arrivals)?),
            Name::Quantity => Value::Quantity(whole(MAX_QUANTITY, Problem::Quantity)?),
            Name::Probability => Value::Probability(constant::read(el)?),
            Name::Cost => Value::Cost(constant::read(el)?),
            Name::UnitCost => Value::UnitCost(constant::read(el)?),
            Name::Interval => Value::Interval(timing::read(el, unit)?),
            Name::Time => Value::Time(timing::read(el, unit)?),
            Name::Needs => return Err(Why::Kind),
        };
        value.fault().map_or(Ok(value), |fault| Err(Why::Refused(fault)))
    }

    /// The element that holds the value. `prefix` is its parent's.
    pub(crate) fn write(&self, prefix: &str) -> Element {
        match self {
            Value::Arrivals(count) | Value::Quantity(count) => constant::write(prefix, f64::from(*count), None),
            Value::Probability(number) | Value::Cost(number) | Value::UnitCost(number) => constant::write(prefix, *number, None),
            Value::Interval(timing) | Value::Time(timing) => timing::write(prefix, timing),
        }
    }
}

/// What a true or false constant says.
pub(crate) fn truth(el: &Element) -> Option<bool> {
    if !el.is(BOOLEAN) {
        return None;
    }
    match el.attr("value")? {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}
