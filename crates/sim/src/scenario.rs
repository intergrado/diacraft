//! What is assumed of a process for one run: how often it starts, how long its work takes, which way tokens go, who does the work and what it costs.

mod distribution;
mod fault;
mod needs;
mod node_data;
mod resource;
mod span;
mod timing;

pub use distribution::{Distribution, Point};
pub use fault::Fault;
pub use needs::{How, Need, Needs};
pub use node_data::NodeData;
pub use resource::Resource;
pub use span::Span;
pub use timing::Timing;

use crate::time::TimeUnit;

/// A scenario: one set of values for the elements of a model.
#[derive(Clone, Debug, PartialEq)]
pub struct Scenario {
    /// The base time unit: results are in it, and a resource's cost by time is for one of it.
    pub unit: TimeUnit,
    /// How long the run lasts. Without one it ends when nothing more can happen.
    pub duration: Option<Span>,
    /// The time at the start that the results leave out.
    pub warm_up: Option<Span>,
    /// What the drawn numbers follow from. BPSim's seed is signed: these are its 64 bits as they are.
    pub seed: u64,
    /// What each element has, as long as [`Model::nodes`](crate::Model::nodes).
    pub nodes: Vec<NodeData>,
    /// The probability of each sequence flow, a share from 0 to 1, as long as [`Model::flows`](crate::Model::flows).
    pub flows: Vec<Option<f64>>,
    pub resources: Vec<Resource>,
}
