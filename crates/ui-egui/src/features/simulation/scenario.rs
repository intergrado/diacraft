//! The scenarios in the Simulation pane: the choice at its top, the card of a scenario's settings and the table of the resources.

mod choice;
mod duration;
mod resources_table;
mod settings_card;

pub(crate) use choice::ScenarioDeletion;
pub(crate) use resources_table::{CellEdit, ResourceTable};
pub(crate) use settings_card::ScenarioCard;
