//! The limits of the data and of a scenario's settings.
//!
//! Data past a limit of the first group is not read at all and is kept as it is ([`Unreadable`](crate::Unreadable)). A value past one of the second is kept unread, and an edit that gives it is refused. The
//! bounds of a value are those of the simulation, which has them too.

pub use diacraft_sim::limits::{MAX_ARRIVALS, MAX_COST, MAX_DAYS, MAX_NEEDS_EACH, MAX_POINTS, MAX_QUANTITY};

/// Most scenarios.
pub const MAX_SCENARIOS: usize = 64;

/// Most entries (`ElementParameters`) of all scenarios together.
pub const MAX_ENTRIES: usize = 100_000;

/// Most elements under `BPSimData`.
pub const MAX_ELEMENTS: usize = 500_000;

/// Most levels of elements under `BPSimData`.
pub const MAX_DEPTH: usize = 64;

/// Most bytes of text of all calendars.
pub const MAX_CALENDAR_BYTES: usize = 4 << 20;

/// Most characters of a selection that is read.
pub const MAX_SELECTION_CHARS: usize = 4_096;

/// Most alternatives in one need.
pub const MAX_ALTERNATIVES: usize = 32;

/// Most characters of a scenario's name, of its author and of its version.
pub const MAX_NAME_CHARS: usize = 255;

/// Most characters of a scenario's description.
pub const MAX_DESCRIPTION_CHARS: usize = 4_096;

/// Most replications.
pub const MAX_REPLICATIONS: u32 = 1_000;
