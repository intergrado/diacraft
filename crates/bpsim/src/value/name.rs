//! The names of the values, and where each stands in an entry.

use crate::schema::{CONTROL, COSTS, RESOURCES, TIMES};

/// The eight values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Name {
    Arrivals,
    Probability,
    Interval,
    Time,
    Cost,
    Needs,
    Quantity,
    UnitCost,
}

impl Name {
    /// All of them, in the order of the specification.
    pub const ALL: [Name; 8] =
        [Name::Arrivals, Name::Probability, Name::Interval, Name::Time, Name::Cost, Name::Needs, Name::Quantity, Name::UnitCost];

    /// The name as commands spell it.
    pub fn word(self) -> &'static str {
        match self {
            Name::Arrivals => "arrivals",
            Name::Probability => "probability",
            Name::Interval => "interval",
            Name::Time => "time",
            Name::Cost => "cost",
            Name::Needs => "needs",
            Name::Quantity => "quantity",
            Name::UnitCost => "unit_cost",
        }
    }

    /// The group of the value in an entry, and its parameter in the group.
    pub(crate) fn place(self) -> (&'static str, &'static str) {
        match self {
            Name::Arrivals => (CONTROL, "TriggerCount"),
            Name::Probability => (CONTROL, "Probability"),
            Name::Interval => (CONTROL, "InterTriggerTimer"),
            Name::Time => (TIMES, "ProcessingTime"),
            Name::Cost => (COSTS, "FixedCost"),
            Name::Needs => (RESOURCES, "Selection"),
            Name::Quantity => (RESOURCES, "Quantity"),
            Name::UnitCost => (COSTS, "UnitCost"),
        }
    }

    /// The value that the parameter `parameter` of the group `group` holds.
    pub(crate) fn at(group: &str, parameter: &str) -> Option<Name> {
        Name::ALL.into_iter().find(|name| name.place() == (group, parameter))
    }
}
