//! What a model must be before anything walks it: within its limits, with every reference leading somewhere it can lead.

use super::lists::Lists;
use super::place_of;
use crate::check::{Refusal, RefusalKind};
use crate::ids::{NodeId, Position as _};
use crate::limits::{MAX_FLOWS, MAX_MESSAGES, MAX_NESTING, MAX_NODES, MAX_PROCESSES};
use crate::model::{Kind, Model};
use crate::tally;

/// The counts of the model and the lengths of its names.
pub(super) fn within_limits(model: &Model) -> Result<(), Refusal> {
    Refusal::over(RefusalKind::Elements, model.nodes.len(), "elements", MAX_NODES)?;
    Refusal::over(RefusalKind::Flows, model.flows.len(), "sequence flows", MAX_FLOWS)?;
    Refusal::over(RefusalKind::MessageFlows, model.messages.len(), "message flows", MAX_MESSAGES)?;
    Refusal::over(RefusalKind::Processes, model.processes.len(), "processes", MAX_PROCESSES)?;
    for process in &model.processes {
        Refusal::long_name(&process.name)?;
    }
    for node in &model.nodes {
        tally::step();
        Refusal::long_name(&node.name)?;
        if let Kind::Start(trigger) | Kind::Catch(trigger) | Kind::Throw(trigger) | Kind::End(trigger) | Kind::Boundary { trigger, .. } = &node.kind {
            Refusal::long_name(trigger.signal().or(trigger.link()).unwrap_or_default())?;
        }
    }
    Ok(())
}

/// Every position the model names is one of its lists.
pub(super) fn references(model: &Model) -> Result<(), Refusal> {
    let is_there = |id: NodeId| id.at() < model.nodes.len();
    for node in &model.nodes {
        tally::step();
        if node.process.at() >= model.processes.len() {
            return Err(Refusal::broken(RefusalKind::Missing, "an element names a process that is not there"));
        }
        if node.parent.is_some_and(|parent| !is_there(parent)) {
            return Err(Refusal::broken(RefusalKind::Missing, "an element names a sub-process that is not there"));
        }
        if matches!(node.kind, Kind::Boundary { on, .. } if !is_there(on)) {
            return Err(Refusal::broken(RefusalKind::Missing, "an event names an activity that is not there"));
        }
    }
    if model.flows.iter().any(|flow| !is_there(flow.from) || !is_there(flow.to)) {
        return Err(Refusal::broken(RefusalKind::Missing, "a sequence flow names an element that is not there"));
    }
    if model.messages.iter().any(|message| !is_there(message.from) || !is_there(message.to)) {
        return Err(Refusal::broken(RefusalKind::Missing, "a message flow names an element that is not there"));
    }
    Ok(())
}

/// Every parent is a sub-process of the same process, and sub-processes stand in each other neither in a circle nor too deep. The walk goes from the
/// top level down by a list.
pub(super) fn nesting(model: &Model, children: &Lists<NodeId>) -> Result<(), Refusal> {
    for node in &model.nodes {
        tally::step();
        let Some(parent) = node.parent.and_then(|parent| model.node(parent)) else { continue };
        if !parent.kind.holds_elements() {
            return Err(Refusal::broken(RefusalKind::Parent, "an element stands in something that is no sub-process"));
        }
        if parent.process != node.process {
            return Err(Refusal::broken(RefusalKind::Parent, "an element stands in a sub-process of another process"));
        }
    }
    let mut level = children.of(place_of(None)).to_vec();
    let (mut reached, mut depth) = (0, 0);
    while !level.is_empty() {
        reached += level.len();
        let sub_process = level.iter().any(|id| model.node(*id).is_some_and(|node| matches!(node.kind, Kind::SubProcess(_))));
        level = level.iter().flat_map(|id| children.of(place_of(Some(*id)))).copied().collect();
        depth += usize::from(sub_process || !level.is_empty());
    }
    if reached < model.nodes.len() {
        return Err(Refusal::broken(RefusalKind::Circle, "its sub-processes stand in each other in a circle"));
    }
    Refusal::over(RefusalKind::Nesting, depth, "sub-processes in each other", MAX_NESTING)
}

/// A sequence flow joins elements of one scope, and an event stands on the edge of an activity of its own scope.
pub(super) fn scopes(model: &Model) -> Result<(), Refusal> {
    for flow in &model.flows {
        tally::step();
        if model.node(flow.from).map(|node| node.scope()) != model.node(flow.to).map(|node| node.scope()) {
            return Err(Refusal::broken(RefusalKind::Crossing, "a sequence flow leads from one process or sub-process into another"));
        }
    }
    for node in &model.nodes {
        tally::step();
        let Kind::Boundary { on, .. } = node.kind else { continue };
        let Some(host) = model.node(on) else { continue };
        if !host.kind.has_edge() {
            return Err(Refusal::broken(RefusalKind::Boundary, "an event stands on the edge of something that is no activity"));
        }
        if host.scope() != node.scope() {
            return Err(Refusal::broken(RefusalKind::Boundary, "an event stands on the edge of an activity of another process or sub-process"));
        }
    }
    Ok(())
}
