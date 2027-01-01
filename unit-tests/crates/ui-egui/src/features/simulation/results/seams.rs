//! What the panel of the results shows the tests, behind the `test-support` feature: the table in front as it is shown, the line over it and a way to make it large.

use std::sync::Arc;

use diacraft_engine::simulation::Cell;

use super::ResultsView;
use super::data::ShownTable;
use crate::app::DiacraftApp;

impl ResultsView {
    /// The table in front and the positions of its rows in the order shown.
    fn shown_rows(&self) -> Option<(&ShownTable, Vec<usize>)> {
        let table = self.front()?;
        Some((table, self.ordered(table)))
    }
}

impl DiacraftApp {
    /// The headings of the table in front, as the person reads them. For tests and agents.
    pub fn simulation_results_headings(&self) -> Vec<String> {
        let Some(table) = self.ui.simulation.results.front() else { return Vec::new() };
        table.columns.iter().zip(&table.sheet.columns).map(|(&column, sheet)| super::heading::heading(column, &sheet.heading)).collect()
    }

    /// The text of each cell of the table in front, in the order shown. For tests and agents.
    pub fn simulation_results_texts(&self) -> Vec<Vec<String>> {
        let view = &self.ui.simulation.results;
        let (Some(data), Some((table, rows))) = (view.data.as_deref(), view.shown_rows()) else { return Vec::new() };
        rows.iter().map(|&row| (0..table.columns.len()).map(|column| data.text(table, row, column)).collect()).collect()
    }

    /// The value of each cell of the table in front, in the order shown. For tests and agents.
    pub fn simulation_results_cells(&self) -> Vec<Vec<Cell>> {
        let Some((table, rows)) = self.ui.simulation.results.shown_rows() else { return Vec::new() };
        rows.iter().filter_map(|&row| table.sheet.rows.get(row).cloned()).collect()
    }

    /// The number each row of the table in front has in its element name, in the order shown. For tests and agents.
    pub fn simulation_results_row_ids(&self) -> Vec<usize> {
        self.ui.simulation.results.shown_rows().map(|(_, rows)| rows).unwrap_or_default()
    }

    /// The rows of the table in front that are marked for a shape selected on the page. For tests and agents.
    pub fn simulation_results_marked(&self) -> Vec<usize> {
        let Some((table, rows)) = self.ui.simulation.results.shown_rows() else { return Vec::new() };
        rows.into_iter().filter(|&row| self.results_row_is_marked(table, row)).collect()
    }

    /// The line above the table. For tests and agents.
    pub fn simulation_results_summary(&self) -> String {
        self.ui.simulation.results.data.as_deref().map(|data| self.results_summary_words(data)).unwrap_or_default()
    }

    /// Repeats the rows of the table in front until it has `rows` of them. For tests of how much of a large table is laid out.
    pub fn pad_simulation_results(&mut self, rows: usize) {
        let view = &mut self.ui.simulation.results;
        let Some(name) = view.front().map(|table| table.name) else { return };
        let Some(data) = view.data.as_mut().map(Arc::make_mut) else { return };
        let Some(table) = data.tables.iter_mut().find(|table| table.name == name) else { return };
        table.sheet.rows = table.sheet.rows.iter().cycle().take(rows).cloned().collect();
        table.shapes = table.shapes.iter().copied().cycle().take(rows).collect();
        table.through = table.through.iter().cloned().cycle().take(rows).collect();
        view.order = None;
    }

    /// Whether an export of the results is under way. For tests and agents.
    pub fn exporting_simulation_results(&self) -> bool {
        self.ui.simulation.export.is_busy()
    }
}
