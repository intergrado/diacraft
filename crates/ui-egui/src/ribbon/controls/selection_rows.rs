//! The rows of a shape's right-click menu that only some selections have: Auto Connect for a shape with arrows, Resources... for activities, and Add Simulation Rows for activities and
//! sequence flows.

use crate::app::DiacraftApp;
use crate::edit::scene::Kind;
use crate::ribbon::spec::{self, Ctl};

impl DiacraftApp {
    /// Takes out of the menu `rows` what the shapes selected do not take.
    pub(super) fn keep_selection_rows(&mut self, rows: &mut Vec<Ctl>) {
        // Auto Connect is in the menu of a shape only while the AutoConnect box is ticked and the shape right-clicked has arrows (`edit/connectors/autoconnect.rs`).
        if rows.iter().any(|ctl| ctl.id == "CanvasAutoConnect") && !self.auto_connect_row_shows() {
            rows.retain(|ctl| ctl.id != "CanvasAutoConnect");
        }
        // Resources... is there only when every shape selected is an activity (`features/resources.rs`).
        if rows.iter().any(|ctl| ctl.command == Some("window.resources")) && self.selected_activities().is_none() {
            rows.retain(|ctl| ctl.command != Some("window.resources"));
        }
        // Add Simulation Rows is in the Data submenu when a shape selected is an activity or a sequence flow (`features/simulation/add_rows.rs`).
        if (rows.iter().any(|ctl| ctl.id == "CanvasData" || ctl.id == "ConnectorData")) && self.shapes_for_simulation_rows().is_some() {
            for ctl in rows.iter_mut() {
                match ctl.id {
                    "CanvasData" => *ctl = spec::CANVAS_DATA_WITH_ROWS,
                    "ConnectorData" => *ctl = spec::CONNECTOR_DATA,
                    _ => {}
                }
            }
        }
    }

    /// Whether the shape right-clicked has the arrows of AutoConnect, and the box that shows them is ticked: a connector has none.
    fn auto_connect_row_shows(&mut self) -> bool {
        let Some((page, id)) = self.current_page().zip(self.ui.edit.context_hit()) else { return false };
        let is_shape = self.ui.edit.scene().and_then(|scene| scene.get(id)).is_some_and(|item| item.kind != Kind::Connector);
        self.autoconnect_box() && is_shape && self.auto_takes(page, id)
    }
}
