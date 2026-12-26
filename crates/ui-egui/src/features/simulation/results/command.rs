//! What `window.simulationResults` does: it shows or hides the results, puts a table in front and sorts it.

use diacraft_engine::Result;
use diacraft_engine::simulation::{Column, TableName};
use serde_json::{Map, Value};

use super::data::ResultsData;
use super::sort::Sort;
use crate::app::DiacraftApp;
use crate::commands::{bad, flag, optional_text};

const ID: &str = "window.simulationResults";

/// What the command asks of the table: the table to put in front, and how to sort it.
struct Asked {
    table: Option<TableName>,
    /// None when the sort is not asked about; `Some(None)` is the order of the process.
    sort: Option<Option<Sort>>,
}

impl DiacraftApp {
    /// Shows or hides the results as `p` says, or turns them the other way when it says nothing.
    pub(in crate::features::simulation) fn simulation_results_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        let shown = flag(ID, p, "shown")?;
        let asks_of_a_table = p.contains_key("table") || p.contains_key("sort") || p.contains_key("descending");
        let asked = if asks_of_a_table { Some(self.asked_of_the_results(p)?) } else { None };
        let is_shown = shown.unwrap_or(asks_of_a_table || !self.ui.simulation.results.is_shown);
        self.ui.simulation.results.is_shown = is_shown;
        if let Some(asked) = asked {
            let view = &mut self.ui.simulation.results;
            if let Some(table) = asked.table {
                view.choose(table);
            }
            if let (Some(sort), Some(table)) = (asked.sort, view.front().map(|table| table.name)) {
                view.sort(table, sort);
            }
        }
        Ok(())
    }

    /// Reads and checks what `p` asks of the table before anything is changed.
    fn asked_of_the_results(&mut self, p: &Map<String, Value>) -> Result<Asked> {
        self.refresh_simulation_results();
        let Some(data) = self.ui.simulation.results.data.as_deref() else {
            return Err(bad(ID, "there are no results to sort or to show a table of: run the simulation first"));
        };
        let table = optional_text(ID, p, "table")?.map(|word| table_of(data, word)).transpose()?;
        let front = table.or_else(|| self.ui.simulation.results.front().map(|table| table.name));
        let descending = flag(ID, p, "descending")?;
        let sort = match p.get("sort") {
            None if descending.is_none() => None,
            Some(Value::Null) => Some(None),
            word => {
                let before = front.and_then(|front| self.ui.simulation.results.sort_of(front));
                let columns = front.and_then(|front| data.table(front)).map(|table| table.columns.as_slice()).unwrap_or_default();
                let column = match word {
                    Some(_) => column_of(columns, optional_text(ID, p, "sort")?.unwrap_or_default())?,
                    None => before.map(|sort| sort.column).ok_or_else(|| bad(ID, "`descending` goes with `sort`"))?,
                };
                let is_descending = descending.unwrap_or(false);
                Some(Some(Sort { column, is_descending }))
            }
        };
        Ok(Asked { table, sort })
    }
}

/// The table that `word` names, which the results must have.
fn table_of(data: &ResultsData, word: &str) -> Result<TableName> {
    let all = [TableName::Processes, TableName::Elements, TableName::Resources, TableName::Run];
    let table = all.into_iter().find(|table| table.words().eq_ignore_ascii_case(word));
    let table = table.ok_or_else(|| bad(ID, "`table` must be processes, elements, resources or run"))?;
    data.table(table)
        .map(|_| table)
        // i18n: A level is a level of detail of the results of a simulation.
        .ok_or_else(|| bad(ID, format!("these results have no table of {}: resources have one at level 3", table.words().to_lowercase())))
}

/// The column of the table in front that `words` names, as `simulation.run` calls it.
fn column_of(columns: &[Column], words: &str) -> Result<Column> {
    let column = columns.iter().copied().find(|column| column.words().eq_ignore_ascii_case(words));
    column.ok_or_else(|| bad(ID, format!("`sort` names no column of this table: {}", diacraft_engine::shown(words, 64))))
}
