//! The simulation view: the process on a page is checked and run beside the drawing, which cannot be changed meanwhile.
//!
//! The window's part. The engine makes a run of the page (`diacraft_engine::simulation`); this keeps the view, steps the run between two frames
//! and shows what came of it. Nothing here writes to the drawing but the commands `simulation.*`, each of which is an undo step.

mod add_rows;
mod checked;
mod commands;
mod counters;
mod finding_rows;
mod level_choice;
pub(crate) mod lock;
mod marks;
mod pane;
mod portion;
mod results;
mod results_dock;
mod running;
mod scenario;
mod scenario_part;
mod signs;
mod status_words;
mod stepping;
mod values;
mod values_part;
mod view;
mod window_state;

pub(crate) use scenario::{ScenarioCard, ScenarioDeletion};

use std::sync::Arc;

use checked::Checked;
use counters::pace::Pace;
use portion::Portion;
use results::{ResultsExport, ResultsView};
use running::Running;
use scenario::{CellEdit, ResourceTable};

/// What the window keeps of the simulation of one drawing.
#[derive(Default)]
pub(crate) struct SimulationState {
    /// The page whose process is checked and run, while the view is on. Another page can be shown meanwhile.
    page: Option<u32>,
    /// The scenario chosen in the pane, by its id. None is the engine's own choice: the first that holds no results.
    scenario: Option<String>,
    /// The level chosen for a drawing without a scenario, which keeps the level otherwise.
    level: Option<u8>,
    /// What the check found, for what it was asked of.
    checked: Option<Arc<Checked>>,
    /// The run under way, or the last one that ended.
    run: Option<Running>,
    /// What a screen reader says of the run: at its start and at its end, not at each count.
    said: String,
    /// What the status bar says once the command that closed the view has taken the notice before it away.
    note: Option<String>,
    /// How much a pass of the window does of a run.
    portion: Portion,
    /// How a run is watched, kept while the window runs.
    pace: Pace,
    /// The table of the resources, for what it was read of.
    resources: Option<Arc<ResourceTable>>,
    /// The cell of that table that has a box to type in.
    editing: Option<CellEdit>,
    /// The results below the drawing while the view is on.
    results: ResultsView,
    /// Export... of the results. It is the window's and not a drawing's ([`SimulationState::hand_over`]), and stays when the view closes, with the dialog that the app gave.
    export: ResultsExport,
    /// Whether the selection of the menu takes rows of a simulation, for what it was asked of.
    rows_check: Option<add_rows::RowsCheck>,
    /// The values of the shapes selected, for what they were asked of.
    shown: Option<Arc<values::Shown>>,
    /// What is typed that no value holds yet.
    drafts: values::Drafts,
    /// The flow of a gateway that the pane lights, by its page and number.
    lit: Option<(u32, u32)>,
    /// The card of a user distribution, while it is open.
    points: Option<values::PointsCard>,
    /// How the person writes numbers, read when the first is shown.
    numbers: values::Numbers,
}

impl SimulationState {
    /// Whether the view is on.
    pub(crate) fn on(&self) -> bool {
        self.page.is_some()
    }

    /// Whether the card of a user distribution is open, which is a dialog.
    pub(crate) fn has_points_card(&self) -> bool {
        self.points.is_some()
    }

    /// Whether a run goes on: it has begun, nobody holds it and it has not ended.
    fn goes_on(&self) -> bool {
        self.run.as_ref().is_some_and(Running::goes_on)
    }

    /// Whether a run has begun and has not ended.
    fn is_under_way(&self) -> bool {
        self.run.as_ref().is_some_and(|run| !run.has_ended())
    }

    /// Gives the state of the drawing that comes to the front, `to`, what is the window's: Export of the results, with the Save dialog, the dialog that is up and the file that is being written, so that
    /// each ends in the window. All else is the drawing's, the scenario and the level chosen for it.
    pub(crate) fn hand_over(&mut self, to: &mut SimulationState) {
        to.export = std::mem::take(&mut self.export);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/features/simulation/fixtures.rs"]
mod fixtures;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/features/simulation/seams.rs"]
mod seams;
