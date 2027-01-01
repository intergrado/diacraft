//! The rows chosen in the table of results, or all of them, put on the clipboard as tab-separated text with their headings, as a file would hold them.

use diacraft_engine::simulation::SimulationSheet;
use diacraft_i18n::tn;
use egui::Context;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Copy: the rows chosen in the order shown, or every row when none is, with a text that a spreadsheet would run as a formula guarded.
    pub(super) fn copy_simulation_results(&mut self, ctx: &Context) {
        let rows = self.ui.simulation.results.rows();
        let Some(table) = self.ui.simulation.results.front() else { return };
        let chosen = &self.ui.simulation.results.selection.rows;
        let is_taken = |row: &usize| chosen.is_empty() || u32::try_from(*row).is_ok_and(|row| chosen.contains(&row));
        let taken: Vec<Vec<_>> = rows.iter().filter(|row| is_taken(row)).filter_map(|&row| table.sheet.rows.get(row).cloned()).collect();
        let count = u64::try_from(taken.len()).unwrap_or(u64::MAX);
        let sheet = SimulationSheet { name: table.name, columns: table.sheet.columns.clone(), rows: taken };
        match sheet.tab_text() {
            Ok(text) => {
                ctx.copy_text(text);
                // i18n: The status bar after rows of the results of a simulation were copied. {n} is how many rows.
                self.set_notice(&tn!(count, "Copied {n} row, with the headings.", "Copied {n} rows, with the headings."));
            }
            Err(why) => self.set_notice(&why),
        }
    }
}
