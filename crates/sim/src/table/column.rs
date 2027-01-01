//! Which columns the tables have.

/// A column of a table of the results.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Column {
    Name,
    Kind,
    Process,
    SubProcess,
    Created,
    Started,
    Completed,
    /// The tokens that reached an end event.
    AtEnds,
    LeastTime,
    MostTime,
    AverageTime,
    TotalTime,
    LeastWait,
    MostWait,
    AverageWait,
    WaitDeviation,
    TotalWait,
    Quantity,
    Utilization,
    Uses,
    FixedCost,
    TimeCost,
    TotalCost,
    /// What a row of the table of the run is about.
    Item,
    /// What it says.
    Value,
}

impl Column {
    /// The heading in words, short enough for a column.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Kind => "Kind",
            Self::Process => "Process",
            Self::SubProcess => "Sub-process",
            Self::Created => "Tokens created",
            Self::Started => "Tokens started",
            Self::Completed => "Tokens completed",
            Self::AtEnds => "Reached an end event",
            Self::LeastTime => "Shortest time",
            Self::MostTime => "Longest time",
            Self::AverageTime => "Average time",
            Self::TotalTime => "Total time",
            Self::LeastWait => "Waiting, shortest",
            Self::MostWait => "Waiting, longest",
            Self::AverageWait => "Waiting, average",
            Self::WaitDeviation => "Waiting, deviation",
            Self::TotalWait => "Waiting, total",
            Self::Quantity => "Quantity",
            Self::Utilization => "Utilization",
            Self::Uses => "Uses",
            Self::FixedCost => "Total fixed cost",
            Self::TimeCost => "Total cost by time",
            Self::TotalCost => "Total cost",
            Self::Item => "Item",
            Self::Value => "Value",
        }
    }
}
