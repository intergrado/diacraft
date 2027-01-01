//! Data > Add Simulation Rows of a shape's menu: which shapes of the selection take the rows of Shape Data that a run reads.

use serde_json::json;

use crate::app::DiacraftApp;

/// Whether a selection takes the rows, for the drawing, its revision, the page and the shapes it was asked of.
pub(crate) type RowsCheck = (u64, u64, u32, Vec<u32>, bool);

impl DiacraftApp {
    /// The page and the shapes selected, when one of them is an activity or a sequence flow. The check is kept while the drawing and the selection stay.
    pub(crate) fn shapes_for_simulation_rows(&mut self) -> Option<(u32, Vec<u32>)> {
        let (page, ids) = self.selection_here()?;
        if ids.is_empty() {
            return None;
        }
        let key = (self.ui.generation, self.session.revision(), page, ids);
        let takes = match &self.ui.simulation.rows_check {
            Some((generation, revision, at, of, takes)) if (*generation, *revision, *at, of) == (key.0, key.1, key.2, &key.3) => *takes,
            _ => {
                let answer = self.session.execute("simulation.values", &json!({"ids": key.3, "page": page}));
                let takes = answer.is_ok_and(|answer| {
                    let kinds = answer["values"].as_array().into_iter().flatten().filter_map(|one| one["kind"].as_str());
                    kinds.into_iter().any(|kind| matches!(kind, "task" | "sub_process" | "call_activity" | "sequence_flow"))
                });
                self.ui.simulation.rows_check = Some((key.0, key.1, key.2, key.3.clone(), takes));
                takes
            }
        };
        takes.then_some((page, key.3))
    }
}
