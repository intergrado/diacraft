//! What the store was asked and has not ended.

use super::{Again, Beat, Desk, ListJob, Progress, ReadJob, Removal, WriteJob};

/// What the store was asked and has not ended. Each goes from one answer of the browser to the next.
pub(super) enum Job {
    List(ListJob),
    Write(WriteJob),
    Read(ReadJob),
    Remove(Removal),
    Beat(Beat),
    Again(Again),
}

impl Job {
    /// Goes on as far as the answers that have come let it.
    pub(super) fn step(&mut self, desk: &mut Desk<'_>) -> Progress {
        match self {
            Job::List(job) => job.step(desk),
            Job::Write(job) => job.step(desk),
            Job::Read(job) => job.step(desk),
            Job::Remove(job) => job.step(desk),
            Job::Beat(job) => job.step(desk),
            Job::Again(job) => job.step(desk),
        }
    }
}
