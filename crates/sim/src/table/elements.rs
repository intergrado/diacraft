//! The table of the elements, with more columns from each level to the next.

use super::{Cell, Column, Table, TableName, range, sum, time};
use crate::ids::Position as _;
use crate::level::Level;
use crate::model::{Gateway, Kind, Model, Node, Unsupported};
use crate::results::{NodeResult, Results};
use crate::time::TimeUnit;

/// A row for each element of the model, in its order. Each is one that a token can reach, or one that the check names because none can.
pub(super) fn table(model: &Model, unit: TimeUnit, results: &Results) -> Table {
    let rows = model.nodes.iter().zip(&results.nodes).map(|(node, result)| row(model, node, result, results.level, unit));
    Table { name: TableName::Elements, columns: columns(results.level), rows: rows.collect() }
}

fn columns(level: Level) -> Vec<Column> {
    let mut columns = vec![Column::Name, Column::Kind, Column::Process, Column::SubProcess];
    if level == Level::Validation {
        columns.push(Column::Completed);
    } else {
        columns.extend([Column::Started, Column::Completed, Column::LeastTime, Column::MostTime, Column::AverageTime, Column::TotalTime]);
    }
    if level >= Level::Resources {
        columns.extend([Column::LeastWait, Column::MostWait, Column::AverageWait, Column::WaitDeviation, Column::TotalWait, Column::FixedCost]);
    }
    columns
}

/// The cells of one element, as many as the [`columns`] of the level.
fn row(model: &Model, node: &Node, result: &NodeResult, level: Level, unit: TimeUnit) -> Vec<Cell> {
    let text = |words: &str| Cell::Text(words.to_owned());
    let process = model.processes.get(node.process.at()).map_or(Cell::None, |process| text(&process.name));
    let around = node.parent.and_then(|parent| model.node(parent)).map_or(Cell::None, |parent| text(&parent.name));
    let mut row = vec![text(&node.name), text(kind_words(&node.kind)), process, around];
    if level > Level::Validation {
        row.push(Cell::Count(result.started));
    }
    row.push(Cell::Count(result.completed));
    if level > Level::Validation {
        row.extend(range(&result.time, unit));
        row.push(sum(result.time.total, result.time.count, unit));
    }
    if level >= Level::Resources {
        row.extend(range(&result.wait, unit));
        row.push(if result.wait.count == 0 { Cell::None } else { time(result.wait.deviation, unit) });
        row.push(sum(result.wait.total, result.wait.count, unit));
        row.push(if node.kind.is_work() { Cell::Money(result.fixed_cost) } else { Cell::None });
    }
    row
}

/// The kind of an element as a word for its column.
fn kind_words(kind: &Kind) -> &'static str {
    match kind {
        Kind::Start(_) => "Start event",
        Kind::Catch(_) | Kind::Throw(_) => "Intermediate event",
        Kind::End(_) => "End event",
        Kind::Boundary { .. } => "Event on an edge",
        Kind::Activity(_) => "Task",
        Kind::SubProcess(_) => "Sub-process",
        Kind::Gateway(Gateway::Exclusive) => "Exclusive gateway",
        Kind::Gateway(Gateway::Parallel) => "Parallel gateway",
        Kind::Gateway(Gateway::Inclusive) => "Inclusive gateway",
        Kind::Gateway(Gateway::Event) => "Event-based gateway",
        Kind::Unsupported(Unsupported::MultipleEvent) => "Event with several triggers",
        Kind::Unsupported(Unsupported::ComplexGateway) => "Complex gateway",
        Kind::Unsupported(Unsupported::StartingGateway) => "Starting event-based gateway",
        Kind::Unsupported(Unsupported::SeveralInstances) => "Activity with several instances",
        Kind::Unsupported(Unsupported::Transaction) => "Transaction",
        Kind::Unsupported(Unsupported::AdHoc) => "Ad hoc sub-process",
        Kind::Unsupported(Unsupported::EventSubProcess) => "Event sub-process",
        Kind::Unsupported(Unsupported::Conversation) => "Conversation",
    }
}
