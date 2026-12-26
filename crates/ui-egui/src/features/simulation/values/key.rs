//! A value that a shape takes in a simulation: its word, its level and the words over its editor.

use diacraft_i18n::tl;

/// A value that a shape takes, in the order of the table of values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Key {
    Arrivals,
    Probability,
    Interval,
    Time,
    Cost,
    Needs,
}

impl Key {
    pub(super) const ALL: [Key; 6] = [Key::Arrivals, Key::Probability, Key::Interval, Key::Time, Key::Cost, Key::Needs];

    /// The word of the value in `simulation.values` and `simulation.set`.
    pub(in super::super) fn word(self) -> &'static str {
        match self {
            Key::Arrivals => "arrivals",
            Key::Probability => "probability",
            Key::Interval => "interval",
            Key::Time => "time",
            Key::Cost => "cost",
            Key::Needs => "needs",
        }
    }

    /// The name that `unread` gives the value by.
    pub(super) fn parameter(self) -> &'static str {
        match self {
            Key::Arrivals => "TriggerCount",
            Key::Probability => "Probability",
            Key::Interval => "InterTriggerTimer",
            Key::Time => "ProcessingTime",
            Key::Cost => "FixedCost",
            Key::Needs => "Selection",
        }
    }

    /// The level from which a run reads the value.
    pub(in super::super) fn level(self) -> u8 {
        match self {
            Key::Arrivals | Key::Probability => 1,
            Key::Interval | Key::Time => 2,
            Key::Cost | Key::Needs => 3,
        }
    }

    /// The words over the value's editor. An interval of an event that is waited for is the time until it happens.
    pub(in super::super) fn label(self, is_wait: bool) -> &'static str {
        match self {
            // i18n: A value of a simulation: how many cases, such as orders, come in.
            Key::Arrivals => tl!("Arrivals"),
            // i18n: A value of a simulation: how likely a way or an event is, in percent.
            Key::Probability => tl!("Probability"),
            // i18n: A value of a simulation: how long an intermediate event waits.
            Key::Interval if is_wait => tl!("Time until it happens"),
            // i18n: A value of a simulation: the time from one case that comes in to the next.
            Key::Interval => tl!("Arrival interval"),
            // i18n: A value of a simulation: how long a task takes.
            Key::Time => tl!("Processing time"),
            // i18n: A value of a simulation: the cost of a task each time it runs.
            Key::Cost => tl!("Fixed cost"),
            // i18n: A value of a simulation: the people and tools that a task needs.
            Key::Needs => tl!("Resources needed"),
        }
    }
}
