//! Puts together the results of a run from what it wrote down, from its resources and from its notes.

use super::{NodeResult, Note, ProcessResult, ResourceResult, Results, Spread};
use crate::book::{Book, ElementRecord, ProcessRecord};
use crate::ids::Position as _;
use crate::level::Level;
use crate::run::Ended;
use crate::time::Ticks;

/// The results of `book` when the run has come to `at`, as `level` shows them: each list in the order of the model's or the scenario's. Below level 2
/// there are no times, and below level 3 no waits, costs or resources.
pub(crate) fn results(book: &Book, level: Level, at: Ticks, ended: Option<Ended>, resources: Vec<ResourceResult>, notes: Vec<Note>) -> Results {
    let nodes = book.elements().iter().map(|record| shown(record, level)).collect();
    let resources = if level >= Level::Resources { resources } else { Vec::new() };
    Results { level, at, ended, processes: processes(book, level), nodes, flows: book.flows().to_vec(), resources, notes }
}

/// The processes, each with the times of its activities without content added up.
fn processes(book: &Book, level: Level) -> Vec<ProcessResult> {
    let mut results: Vec<ProcessResult> = book.processes().iter().map(ProcessRecord::result).collect();
    if level < Level::Time {
        for result in &mut results {
            result.time = Spread::default();
        }
        return results;
    }
    for (process, total) in book.elements().iter().filter_map(ElementRecord::work) {
        if let Some(result) = results.get_mut(process.at()) {
            result.task_total = result.task_total.saturating_add(total);
        }
    }
    results
}

/// The result of an element, as `level` shows it.
fn shown(record: &ElementRecord, level: Level) -> NodeResult {
    let mut node = record.result();
    if level < Level::Time {
        node.time = Spread::default();
    }
    if level < Level::Resources {
        node.wait = Spread::default();
        node.fixed_cost = 0.0;
    }
    node
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/results/build/tests.rs"]
mod tests;
