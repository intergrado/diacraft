//! Why something the data holds is kept and not used.

use std::fmt;

use crate::error::Problem;

/// Why a value is kept unread.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// A run at levels 1 to 3 does not use the parameter.
    Unused,
    /// The value is for the times of a calendar.
    Calendar,
    Expression,
    Enumeration,
    /// It is another kind of a value than its parameter takes here.
    Kind,
    /// A number is missing or is none.
    Number,
    /// Its unit of time is none of BPSim's.
    Unit,
    /// It breaks a rule of its value.
    Refused(Problem),
    /// The parameter has a value before it.
    Second,
    /// A selection names something else than a resource of the drawing.
    Resource,
    /// The activity asks for all of some resources and for any one of others.
    Mixed,
}

impl fmt::Display for Why {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Why::Refused(problem) => return write!(out, "{problem}"),
            Why::Unused => "A simulation does not use this value.",
            Why::Calendar => "The value belongs to a calendar.",
            Why::Expression => "The value is an expression.",
            Why::Enumeration => "The value is a list of values.",
            Why::Kind => "The value is of another kind.",
            Why::Number => "A number of the value is missing or not valid.",
            Why::Unit => "The unit of time is not known.",
            Why::Second => "Another value stands before it.",
            Why::Resource => "The expression names no resource of the drawing.",
            Why::Mixed => "The activity needs all of some resources and any one of others.",
        })
    }
}
