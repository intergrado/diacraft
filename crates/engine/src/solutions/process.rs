//! What a BPMN page says of its process, read once for everyone who asks: a query, a report, a simulation, an export.

pub mod simulation;

pub(crate) mod bpmn_page;
pub(crate) mod documentation;
pub(crate) mod drawio_rows;
pub(crate) mod flow_ask;
pub(crate) mod flow_gate;
pub(crate) mod graph;
pub(crate) mod may_join;
pub(crate) mod new_flow;
pub(crate) mod properties;
pub(crate) mod resources;
pub(crate) mod settings;
pub(crate) mod words;
