//! The result of one element.

use super::Spread;

/// What a run counted at an element.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeResult {
    /// The tokens that came to it.
    pub started: u64,
    /// The tokens that were done there. One that was still inside at the end is not among them.
    pub completed: u64,
    /// The time a token spent there, its wait among it.
    pub time: Spread,
    /// The time a token waited there for resources.
    pub wait: Spread,
    /// What an activity cost in all, apart from its resources.
    pub fixed_cost: f64,
}
