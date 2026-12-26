//! The rows of a shape's right-click menu that only some selections have: Resources... for activities, and Add Simulation Rows for activities and sequence flows.

use crate::app::DiacraftApp;
use crate::ribbon::spec::{self, Ctl};

impl DiacraftApp {
    /// Takes out of the menu `rows` what the shapes selected do not take.
    pub(super) fn keep_selection_rows(&mut self, rows: &mut Vec<Ctl>) {
        // Resources... is there only when every shape selected is an activity (`features/resources.rs`).
        if rows.iter().any(|ctl| ctl.command == Some("window.resources")) && self.selected_activities().is_none() {
            rows.retain(|ctl| ctl.command != Some("window.resources"));
        }
        // Add Simulation Rows is in the Data submenu when a shape selected is an activity or a sequence flow (`features/simulation/add_rows.rs`). A connector's menu has no Data of its own.
        let is_connector_menu = rows.iter().any(|ctl| ctl.id == "ConnectorDelete");
        if (is_connector_menu || rows.iter().any(|ctl| ctl.id == "CanvasData")) && self.shapes_for_simulation_rows().is_some() {
            for ctl in rows.iter_mut().filter(|ctl| ctl.id == "CanvasData") {
                *ctl = spec::CANVAS_DATA_WITH_ROWS;
            }
            if is_connector_menu {
                rows.push(spec::CONNECTOR_DATA);
            }
        }
    }
}
