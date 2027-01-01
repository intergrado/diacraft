//! What is counted of one resource, from which its result follows.

use crate::results::ResourceResult;
use crate::scenario::Resource;
use crate::time::{Ticks, TimeUnit, exact, wide};

/// The units of one resource: how many there are, how many are in use, and for how long they were. All of it is in whole numbers until
/// [`Count::result`], so a sum of many small times loses nothing.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Count {
    quantity: u32,
    in_use: u32,
    /// The end of the warm-up. What comes before it has no figure.
    from: Ticks,
    /// Up to when `busy` is counted: the last change of `in_use`, or the end of the warm-up when that is later.
    since: Ticks,
    /// The units in use added up over the time, in ticks.
    busy: u128,
    /// How many units were taken.
    uses: u64,
    /// What a unit costs each time it is taken.
    fixed_cost: f64,
    /// What a unit costs for each `unit` of use.
    unit_cost: f64,
    unit: TimeUnit,
}

impl Count {
    /// The units of `resource`, all free, whose cost by time is for one `unit`. Its figures begin at `from`.
    pub(super) fn new(resource: &Resource, unit: TimeUnit, from: Ticks) -> Self {
        let Resource { quantity, fixed_cost, unit_cost, .. } = *resource;
        Self { quantity, in_use: 0, from, since: from, busy: 0, uses: 0, fixed_cost, unit_cost, unit }
    }

    pub(super) fn in_use(&self) -> u32 {
        self.in_use
    }

    pub(super) fn free(&self) -> u32 {
        self.quantity.saturating_sub(self.in_use)
    }

    /// Work begins at `now` and takes `units`, which the caller has seen to be free. Each of them is charged for now.
    pub(super) fn take(&mut self, units: u32, now: Ticks) {
        self.count_to(now);
        self.in_use = self.in_use.saturating_add(units);
        if now >= self.from {
            self.uses = self.uses.saturating_add(u64::from(units));
        }
    }

    /// `units` that were taken are free from `now` on.
    pub(super) fn give(&mut self, units: u32, now: Ticks) {
        self.count_to(now);
        self.in_use = self.in_use.saturating_sub(units);
    }

    /// The figures when the run has come to `at`. Units still in use count up to there.
    pub(super) fn result(&self, at: Ticks) -> ResourceResult {
        let busy = self.busy_at(at);
        let available = over(self.quantity, self.from, at);
        let fixed_cost = exact(self.uses) * self.fixed_cost;
        let time_cost = wide(busy) / exact(self.unit.ticks()) * self.unit_cost;
        ResourceResult {
            uses: self.uses,
            busy,
            available,
            utilization: (available > 0).then(|| wide(busy) / wide(available)),
            fixed_cost,
            time_cost,
            total_cost: fixed_cost + time_cost,
        }
    }

    /// Counts the time up to `now` with the units that were in use until then.
    fn count_to(&mut self, now: Ticks) {
        self.busy = self.busy_at(now);
        self.since = self.since.max(now);
    }

    fn busy_at(&self, now: Ticks) -> u128 {
        self.busy.saturating_add(over(self.in_use, self.since, now))
    }
}

/// `units` added up over the time from `from` to `to`, in ticks: 0 when `to` is the earlier one.
fn over(units: u32, from: Ticks, to: Ticks) -> u128 {
    u128::from(units) * u128::from(to.0.saturating_sub(from.0))
}
