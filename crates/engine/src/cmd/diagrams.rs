//! The commands that build and lay out whole diagrams: org charts, process maps, relayout, schedules, gardens and electrical panels, the queries of a BPMN page, and the values
//! of its simulation.

pub(super) mod bpmn;
pub(super) mod garden;
mod org_people;
pub(super) mod org_photos;
pub(super) mod orgchart;
pub(super) mod panel;
pub(super) mod process;
pub(super) mod process_document;
pub(super) mod relayout;
pub(super) mod schedule;
pub(super) mod simulation;
pub(super) mod subprocess;
