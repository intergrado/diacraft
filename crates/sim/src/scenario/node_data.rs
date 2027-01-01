//! What a scenario says of one element.

use super::{Needs, Timing};

/// The values of one element. Each kind of element reads some of them, and passes over the rest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeData {
    /// A start event, or an activity without an incoming flow: how many tokens arrive.
    pub arrivals: Option<u32>,
    /// The same elements: the time between two arrivals.
    pub interval: Option<Timing>,
    /// An activity: how long its work takes. A catching event or one on an edge: the time until it happens.
    pub time: Option<Timing>,
    /// An event on an edge: how likely it happens, a share from 0 to 1. It counts when nobody sends to the event and the level reads no time of it.
    pub probability: Option<f64>,
    /// An activity: the resources it needs.
    pub needs: Option<Needs>,
    /// An activity: what it costs each time it runs.
    pub fixed_cost: Option<f64>,
}
