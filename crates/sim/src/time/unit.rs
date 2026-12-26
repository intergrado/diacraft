//! The units a time is given in.

/// A unit of time, one of BPSim's six. A day has 24 hours and a year 365 days.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimeUnit {
    Millisecond,
    Second,
    Minute,
    Hour,
    Day,
    Year,
}

impl TimeUnit {
    /// How many [`Ticks`](crate::Ticks) one of it has.
    #[must_use]
    pub const fn ticks(self) -> u64 {
        match self {
            Self::Millisecond => 1_000,
            Self::Second => 1_000_000,
            Self::Minute => 60_000_000,
            Self::Hour => 3_600_000_000,
            Self::Day => 86_400_000_000,
            Self::Year => 31_536_000_000_000,
        }
    }
}
