//! The commands of a BPMN page, documented in `docs/commands/diagrams.md`.

pub(in crate::cmd) mod attach;

mod documentation;
mod graph;
mod may_join;
mod process_properties;
mod raci;
mod resources;

use super::super::CommandSpec;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    let mut specs = documentation::specs();
    specs.extend(graph::specs());
    specs.extend(may_join::specs());
    specs.extend(process_properties::specs());
    specs.extend(raci::specs());
    specs.extend(resources::specs());
    specs.extend(attach::specs());
    specs
}
