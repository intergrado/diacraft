//! How much a pass of the window does of a run.

use std::time::Duration;

/// How much of a run one pass of the window works through, so that the window stays alive: [`Portion::events`] at a time until [`Portion::LONGEST`] is over or
/// [`Portion::times`] are done, whichever comes first. How a run is shared out changes no result.
#[derive(Clone, Copy, Debug)]
pub(super) struct Portion {
    /// The events between two looks at the time.
    pub events: u32,
    /// The most times that many events are worked through.
    pub times: u32,
}

impl Portion {
    /// How long a pass works at a run.
    pub(super) const LONGEST: Duration = Duration::from_millis(8);
}

impl Default for Portion {
    fn default() -> Self {
        Portion { events: 2_000, times: 50 }
    }
}
