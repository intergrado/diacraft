//! The table of the resources, which ends with the sums of their costs.

use super::{Cell, Column, Table, TableName};
use crate::results::{ResourceResult, Results};
use crate::scenario::{Resource, Scenario};

/// A row for each resource that the results tell of, and after them one for the sums of the three costs.
pub(super) fn table(scenario: &Scenario, results: &Results) -> Table {
    let mut rows: Vec<Vec<Cell>> = scenario.resources.iter().zip(&results.resources).map(row).collect();
    if !rows.is_empty() {
        rows.push(sums(results.resources.get(..rows.len()).unwrap_or_default()));
    }
    let columns = vec![Column::Name, Column::Quantity, Column::Utilization, Column::Uses, Column::FixedCost, Column::TimeCost, Column::TotalCost];
    Table { name: TableName::Resources, columns, rows }
}

fn row((resource, result): (&Resource, &ResourceResult)) -> Vec<Cell> {
    vec![
        Cell::Text(resource.name.clone()),
        Cell::Count(u64::from(resource.quantity)),
        // With nothing available there is no utilization, which is not 0.
        result.utilization.map_or(Cell::None, Cell::Share),
        Cell::Count(result.uses),
        Cell::Money(result.fixed_cost),
        Cell::Money(result.time_cost),
        Cell::Money(result.total_cost),
    ]
}

fn sums(results: &[ResourceResult]) -> Vec<Cell> {
    let of = |cost: fn(&ResourceResult) -> f64| Cell::Money(results.iter().map(cost).sum());
    let (fixed, time, total) = (of(|result| result.fixed_cost), of(|result| result.time_cost), of(|result| result.total_cost));
    vec![Cell::Text("Total".to_owned()), Cell::None, Cell::None, Cell::None, fixed, time, total]
}
