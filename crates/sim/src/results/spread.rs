//! Many times in six figures.

use crate::time::Ticks;

/// The shortest, longest and average of a number of times, in ticks. Without any, all is 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spread {
    pub count: u64,
    pub least: Ticks,
    pub most: Ticks,
    pub total: u128,
    pub average: f64,
    /// The standard deviation of the whole group, not of a sample.
    pub deviation: f64,
}
