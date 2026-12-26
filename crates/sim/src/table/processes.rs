//! The table of the processes: their tokens, and from level 2 on their times.

use super::{Cell, Column, Table, TableName, range, sum};
use crate::book::{Role, roles};
use crate::ids::Position as _;
use crate::level::Level;
use crate::model::Model;
use crate::results::Results;
use crate::time::TimeUnit;

/// A row for each process: its name, its tokens, and from level 2 on the times of its arrivals and the total time of its activities.
pub(super) fn table(model: &Model, unit: TimeUnit, results: &Results) -> Table {
    let timed = results.level > Level::Validation;
    let mut columns = vec![Column::Name, Column::Created, Column::Completed, Column::AtEnds];
    if timed {
        columns.extend([Column::LeastTime, Column::MostTime, Column::AverageTime, Column::TotalTime]);
    }
    let worked = times_worked(model, results);
    let rows = model.processes.iter().zip(&results.processes).enumerate().map(|(at, (process, result))| {
        let name = Cell::Text(process.name.clone());
        let mut row = vec![name, Cell::Count(result.created), Cell::Count(result.completed), Cell::Count(result.at_ends)];
        if timed {
            row.extend(range(&result.time, unit));
            row.push(sum(result.task_total, worked.get(at).copied().unwrap_or(0), unit));
        }
        row
    });
    Table { name: TableName::Processes, columns, rows: rows.collect() }
}

/// For each process, how many times of its activities without content went into its total.
fn times_worked(model: &Model, results: &Results) -> Vec<u64> {
    let mut counts = vec![0_u64; model.processes.len()];
    for ((node, role), result) in model.nodes.iter().zip(roles(model)).zip(&results.nodes) {
        if let Some(count) = counts.get_mut(node.process.at()).filter(|_| role == Role::Task) {
            *count = count.saturating_add(result.time.count);
        }
    }
    counts
}
