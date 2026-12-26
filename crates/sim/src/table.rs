//! The results as tables: rows and columns that a window shows and an export writes.

mod column;
mod elements;
mod name;
mod processes;
mod resources;
mod run;

pub use column::Column;
pub use name::TableName;

use crate::model::Model;
use crate::results::{Results, Spread};
use crate::scenario::Scenario;
use crate::time::{TimeUnit, exact, wide};

/// A table: a heading for each column, and as many cells in each row.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub name: TableName,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Cell>>,
}

/// One cell, not rounded and not written out: whoever shows it knows the person's format.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    Count(u64),
    /// A time in [`Scenario::unit`].
    Time(f64),
    Money(f64),
    /// A share from 0 to 1.
    Share(f64),
    /// Nothing to tell, which is not 0.
    None,
}

/// The tables of `results`: the processes, the elements, the resources and the run itself, in that order. A table without rows is left out, and what
/// the level of the results does not look at has no column.
///
/// `model` and `scenario` are those of the run. A name stands as a person wrote it, so whoever writes the cells into a file guards it there.
#[must_use]
pub fn tables(model: &Model, scenario: &Scenario, results: &Results) -> Vec<Table> {
    let all = [
        processes::table(model, scenario.unit, results),
        elements::table(model, scenario.unit, results),
        resources::table(scenario, results),
        run::table(scenario, results),
    ];
    all.into_iter().filter(|table| !table.rows.is_empty()).collect()
}

/// A time of `ticks`, which may hold a part of one, in `unit`.
fn time(ticks: f64, unit: TimeUnit) -> Cell {
    Cell::Time(ticks / exact(unit.ticks()))
}

/// The shortest, longest and average of `spread`, empty and not 0 when it has no value.
fn range(spread: &Spread, unit: TimeUnit) -> [Cell; 3] {
    if spread.count == 0 {
        return [Cell::None, Cell::None, Cell::None];
    }
    [Cell::Time(spread.least.in_unit(unit)), Cell::Time(spread.most.in_unit(unit)), time(spread.average, unit)]
}

/// A sum of times, empty when none of the `count` of them went into it.
fn sum(total: u128, count: u64, unit: TimeUnit) -> Cell {
    if count == 0 { Cell::None } else { time(wide(total), unit) }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/table/tests.rs"]
mod tests;
