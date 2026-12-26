//! A table of a simulation's results as a window shows it and a file holds it: headings that name their units, and what each column measures.

use diacraft_data::Separator;
use diacraft_sim::{Cell, Column, Table, TableName, TimeUnit};

use super::export::delimited;
use crate::report::MAX_EXPORT_BYTES;

/// A table of the results, ready to be shown or written.
#[derive(Clone, Debug, PartialEq)]
pub struct SimulationSheet {
    pub name: TableName,
    pub columns: Vec<SheetColumn>,
    /// The cells as the run made them, not rounded. A time of the table of the run has its unit in the item beside it.
    pub rows: Vec<Vec<Cell>>,
}

/// A column with its heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetColumn {
    /// The heading as a person reads it, with the unit of a time or of an amount of money, such as `Average time (min)` and `Total cost (USD)`.
    pub heading: String,
    pub measure: Measure,
}

/// What the cells of a column are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    /// Text, or in the table of the run a time or a text in turn.
    Words,
    /// A whole number.
    Count,
    /// A time in the unit of the scenario.
    Time,
    /// An amount in the currency of the scenario.
    Money,
    /// A share from 0 to 1.
    Share,
}

impl SimulationSheet {
    /// The headings where a share stands as a number from 0 to 1 and not as a percentage: a column of shares then says so.
    #[must_use]
    pub fn number_headings(&self) -> Vec<String> {
        let heading = |column: &SheetColumn| match column.measure {
            Measure::Share => format!("{} (share)", column.heading),
            Measure::Words | Measure::Count | Measure::Time | Measure::Money => column.heading.clone(),
        };
        self.columns.iter().map(heading).collect()
    }

    /// The table as the text of the `.tsv` file of an export, with line feeds and without the byte order mark: what a program that writes no file prints.
    ///
    /// # Errors
    /// The text would pass the most that a file of an export takes.
    pub fn tab_text(&self) -> Result<String, String> {
        let made = delimited(self, Separator::Tab, MAX_EXPORT_BYTES).map_err(|problem| problem.message)?;
        let text = String::from_utf8_lossy(&made.bytes);
        Ok(text.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
    }
}

/// The table `table` of the results of a run whose times are in `unit` and whose amounts of money are in `currency`.
#[must_use]
pub fn sheet(table: &Table, unit: TimeUnit, currency: &str) -> SimulationSheet {
    let time = diacraft_bpsim::unit::write(unit);
    let column = |column: &Column| {
        let measure = measure_of(*column);
        let heading = match measure {
            Measure::Time => format!("{} ({time})", column.words()),
            Measure::Money => format!("{} ({currency})", column.words()),
            Measure::Words | Measure::Count | Measure::Share => column.words().to_owned(),
        };
        SheetColumn { heading, measure }
    };
    let mut rows = table.rows.clone();
    if table.name == TableName::Run {
        // The values of this table are of different kinds, so no heading can name a unit for them.
        for row in &mut rows {
            if let [Cell::Text(item), Cell::Time(_)] = row.as_mut_slice() {
                *item = format!("{item} ({time})");
            }
        }
    }
    SimulationSheet { name: table.name, columns: table.columns.iter().map(column).collect(), rows }
}

fn measure_of(column: Column) -> Measure {
    match column {
        Column::Name | Column::Kind | Column::Process | Column::SubProcess | Column::Item | Column::Value => Measure::Words,
        Column::Created | Column::Started | Column::Completed | Column::AtEnds | Column::Quantity | Column::Uses => Measure::Count,
        Column::LeastTime
        | Column::MostTime
        | Column::AverageTime
        | Column::TotalTime
        | Column::LeastWait
        | Column::MostWait
        | Column::AverageWait
        | Column::WaitDeviation
        | Column::TotalWait => Measure::Time,
        Column::Utilization => Measure::Share,
        Column::FixedCost | Column::TimeCost | Column::TotalCost => Measure::Money,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/sheet/tests.rs"]
mod tests;
