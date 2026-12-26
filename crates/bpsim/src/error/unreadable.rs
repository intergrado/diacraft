//! The limit that data passes.

use std::fmt;

/// The limit that the data of a drawing passes. Such data is kept as it is and not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    Scenarios,
    Entries,
    Elements,
    Depth,
    Calendars,
    /// The data of a file gives its prefixes other meanings than the data before it, on too many elements to say so on each.
    Namespaces,
}

impl fmt::Display for Unreadable {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Unreadable::Scenarios => "The simulation has more than 64 scenarios.",
            Unreadable::Entries => "The simulation has values for more than 100,000 elements.",
            Unreadable::Elements => "The simulation has more than 500,000 XML elements.",
            Unreadable::Depth => "The XML elements of the simulation stand more than 64 levels deep.",
            Unreadable::Calendars => "The calendars of the simulation have more than 4 MiB of text.",
            Unreadable::Namespaces => "The XML namespaces of the simulation's parts cannot stand in one element.",
        })
    }
}

impl std::error::Error for Unreadable {}
