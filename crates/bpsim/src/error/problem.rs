//! Why an edit is refused.

use std::fmt;

use diacraft_sim::Fault;

/// Why an edit is refused. Nothing has changed then. The words name what a person can mend.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// There is no scenario with this id.
    NoScenario(String),
    /// The scenario of this name holds the results of a run.
    Output(String),
    /// Another scenario has this name.
    NameTaken(String),
    /// The scenario `name` cannot go: `by` takes values from it.
    Inherited {
        name: String,
        by: String,
    },
    /// There are 64 scenarios.
    TooManyScenarios,
    /// The data would pass a limit of the read, and the drawing would open without it.
    TooLarge,
    Probability,
    Arrivals,
    Quantity,
    Cost,
    Time,
    /// The numbers of a distribution make none.
    Distribution(Fault),
    /// A distribution has more points than are read.
    TooManyPoints,
    /// An activity has more needs, or a need more alternatives, than are read.
    TooManyNeeds,
    /// This resource is named twice in one call.
    Twice(u32),
    Name,
    Description,
    Author,
    Version,
    /// A text holds a character that XML has no place for.
    Letters,
    Currency,
    Replications,
    Duration,
    /// The warm-up would be as long as the duration or longer.
    WarmUp,
}

impl fmt::Display for Problem {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Problem::NoScenario(id) => return write!(out, "The drawing has no scenario {id}."),
            Problem::Output(name) => return write!(out, "{name} holds the results of a run. Choose another scenario."),
            Problem::NameTaken(name) => return write!(out, "Another scenario is named {name}."),
            Problem::Inherited { name, by } => return write!(out, "{by} takes values from {name}. Delete {by} first."),
            Problem::Distribution(fault) => return write!(out, "{fault}"),
            Problem::Twice(resource) => return write!(out, "Resource {resource} is named twice."),
            Problem::TooManyScenarios => "A drawing holds at most 64 scenarios.",
            Problem::TooLarge => "The simulation would be larger than DiaCraft reads.",
            Problem::Probability => "A probability is from 0 to 1.",
            Problem::Arrivals => "Arrivals are a whole number from 0 to 1,000,000,000.",
            Problem::Quantity => "A quantity is a whole number from 0 to 1,000,000.",
            Problem::Cost => "A cost is from 0 to 1,000,000,000,000,000.",
            Problem::Time => "A time is from 0 to 36,500 days.",
            Problem::TooManyPoints => "A distribution has at most 1,000 points.",
            Problem::TooManyNeeds => "An activity has at most 32 needs.",
            Problem::Name => "A scenario's name has 1 to 255 characters.",
            Problem::Description => "A description has at most 4,096 characters.",
            Problem::Author => "An author has at most 255 characters.",
            Problem::Version => "A version has at most 255 characters.",
            Problem::Letters => "The text holds a character that a file cannot keep.",
            Problem::Currency => "A currency is three letters from A to Z.",
            Problem::Replications => "Replications are a whole number from 1 to 1,000.",
            Problem::Duration => "A duration is above 0 and at most 36,500 days.",
            Problem::WarmUp => "The warm-up is as long as the run.",
        })
    }
}

impl std::error::Error for Problem {}
