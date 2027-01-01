//! The open drawings of the window. The one in front keeps its state where the window always had it, in the fields of
//! [`DiacraftApp`](crate::app::DiacraftApp); every other one is parked, and a switch swaps the two, so that nothing that reads the drawing
//! has to know there is more than one. A tab is one window of one drawing: the row shows the drawings in the order they were opened, the
//! windows of one drawing together, and a stack keeps which drawing was in front before which.

mod already_open;
mod behind;
mod close;
mod close_command;
mod close_order;
mod copy_name;
mod id;
mod move_command;
mod names;
mod open;
mod open_command;
mod order;
mod owners;
mod parked_drawing;
mod row;
mod rule_sets;
mod set;
mod state;
mod switch;
mod tab;
mod title;

pub(crate) use already_open::OpenFiles;
pub(crate) use copy_name::CopyName;
pub(crate) use id::DrawingId;
pub(crate) use open::Place;
pub(crate) use open_command::ID as OPEN_DRAWING;
pub(crate) use parked_drawing::ParkedDrawing;
pub(crate) use row::{ALL_TABS, drop_place, fit_row, tabs_room};
pub(crate) use rule_sets::RulesStamps;
pub(crate) use set::Drawings;
pub(crate) use tab::{Tab, step};
pub(crate) use title::{WindowName, has_no_name, title_of};
