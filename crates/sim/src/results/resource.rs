//! The result of one resource.

/// How a resource was used, and what it cost.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceResult {
    /// How many units were taken in all.
    pub uses: u64,
    /// The units in use added up over the run, in ticks.
    pub busy: u128,
    /// The units there were added up over the run, in ticks.
    pub available: u128,
    /// The busy time as a share of the available time, or none when nothing was available.
    pub utilization: Option<f64>,
    /// What its uses cost.
    pub fixed_cost: f64,
    /// What its busy time cost.
    pub time_cost: f64,
    pub total_cost: f64,
}
