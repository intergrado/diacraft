//! The test vectors, each a whole run through `Run::new`, `step` and `results`, one test a vector. A vector of
//! level 4 needs calendars, which the crate has not. Whole numbers and the money of the examples are compared exactly, the rest within 1e-9
//! of their size.

mod events;
mod flow;
mod messages;
mod resources;

use diacraft_sim::{NodeId, Results, Spread, TimeUnit};

use crate::models::counts;

/// Whether `found` is `wanted` within 1e-9 of its size.
fn close(found: f64, wanted: f64) -> bool {
    (found - wanted).abs() <= 1e-9 * wanted.abs()
}

/// How many times `spread` has, and the least, most, average and total of them in minutes.
fn figures(spread: &Spread) -> (u64, f64, f64, f64, f64) {
    let minutes = |ticks: f64| ticks / 60_000_000.0;
    let total = u32::try_from(spread.total / 60_000_000).unwrap();
    (spread.count, spread.least.in_unit(TimeUnit::Minute), spread.most.in_unit(TimeUnit::Minute), minutes(spread.average), f64::from(total))
}

/// The times of the tokens that completed `node`.
fn times(results: &Results, node: NodeId) -> (u64, f64, f64, f64, f64) {
    figures(&results.nodes[node.0 as usize].time)
}

/// The waits for resources at `node`.
fn waits(results: &Results, node: NodeId) -> (u64, f64, f64, f64, f64) {
    figures(&results.nodes[node.0 as usize].wait)
}

/// The tokens that came to and completed each of `nodes`.
fn all<const N: usize>(results: &Results, nodes: [NodeId; N]) -> [(u64, u64); N] {
    nodes.map(|node| counts(results, node))
}
