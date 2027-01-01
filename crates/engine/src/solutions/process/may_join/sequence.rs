//! The refusals of a sequence flow, in the order in which they are tried.

use diacraft_bpmn::model::{Task, Trigger};

use super::Row;
use super::end::End;
use super::pair::Pair;
use super::reason::Reason;
use crate::solutions::process::graph::ElementKind;

pub(super) const ROWS: &[Row] = &[
    Row { reason: Reason::NotAFlowObject, needs_both: false, applies: not_a_flow_object },
    Row { reason: Reason::IntoStart, needs_both: false, applies: into_start },
    Row { reason: Reason::OutOfEnd, needs_both: false, applies: out_of_end },
    Row { reason: Reason::EventSubprocess, needs_both: false, applies: event_subprocess },
    Row { reason: Reason::CompensationActivity, needs_both: false, applies: compensation_activity },
    Row { reason: Reason::IntoInstantiating, needs_both: false, applies: into_instantiating },
    Row { reason: Reason::IntoAttachedEvent, needs_both: false, applies: into_attached_event },
    Row { reason: Reason::OutOfAttachedCompensation, needs_both: false, applies: out_of_attached_compensation },
    Row { reason: Reason::IntoCatchingLink, needs_both: false, applies: into_catching_link },
    Row { reason: Reason::LinkBothWays, needs_both: false, applies: link_both_ways },
    Row { reason: Reason::CrossesPool, needs_both: true, applies: crosses_pool },
    Row { reason: Reason::CrossesSubprocess, needs_both: true, applies: crosses_subprocess },
    Row { reason: Reason::EventGatewayTarget, needs_both: true, applies: event_gateway_target },
    Row { reason: Reason::EventGatewayMix, needs_both: true, applies: event_gateway_mix },
];

fn not_a_flow_object(pair: &Pair<'_>) -> bool {
    // A shape whose rows fit no one figure is of no kind that is asked for.
    pair.any(|end| end.kind != ElementKind::Unknown && !end.kind.is_flow_object())
}

/// A start event on the edge of an expanded sub-process takes a flow from outside. While the other end is loose, that is not known.
fn into_start(pair: &Pair<'_>) -> bool {
    let Some(start) = pair.to.filter(End::is_start) else { return false };
    start.on_edge_of.is_none_or(|sub_process| pair.from.is_some_and(|from| from.is_inside(pair.graph, sub_process)))
}

/// An end event on the edge of an expanded sub-process leads outside.
fn out_of_end(pair: &Pair<'_>) -> bool {
    let Some(end) = pair.from.filter(End::is_end) else { return false };
    end.on_edge_of.is_none_or(|sub_process| pair.to.is_some_and(|to| to.is_inside(pair.graph, sub_process)))
}

fn event_subprocess(pair: &Pair<'_>) -> bool {
    pair.any(End::is_event_sub_process)
}

fn compensation_activity(pair: &Pair<'_>) -> bool {
    pair.any(End::is_for_compensation)
}

fn into_instantiating(pair: &Pair<'_>) -> bool {
    pair.to.is_some_and(|to| to.instantiates)
}

fn into_attached_event(pair: &Pair<'_>) -> bool {
    pair.to.is_some_and(|to| to.is_boundary_event())
}

fn out_of_attached_compensation(pair: &Pair<'_>) -> bool {
    pair.from.is_some_and(|from| from.is_boundary_event() && from.trigger() == Some(Trigger::Compensation))
}

fn into_catching_link(pair: &Pair<'_>) -> bool {
    pair.to.is_some_and(|to| to.is_catching() && is_link(&to))
}

fn link_both_ways(pair: &Pair<'_>) -> bool {
    let is_to_itself = pair.both().is_some_and(|(from, to)| !from.is_fresh() && from.element == to.element);
    pair.from.is_some_and(|from| is_link(&from) && (is_to_itself || pair.has_incoming(&from)))
        || pair.to.is_some_and(|to| is_link(&to) && pair.has_outgoing(&to))
}

fn is_link(end: &End) -> bool {
    end.trigger() == Some(Trigger::Link)
}

fn crosses_pool(pair: &Pair<'_>) -> bool {
    pair.both().is_some_and(|(from, to)| from.pool != to.pool)
}

fn crosses_subprocess(pair: &Pair<'_>) -> bool {
    pair.both().is_some_and(|(from, to)| from.has_known_scope() && to.has_known_scope() && from.scope != to.scope)
}

fn event_gateway_target(pair: &Pair<'_>) -> bool {
    pair.both().is_some_and(|(from, to)| from.is_event_gateway() && !may_follow_an_event_gateway(&to))
}

/// Whether an event-based gateway leads to such a shape. A new event and a new task do before their trigger or type is set, and a word that is no kind is not held against
/// the shape.
fn may_follow_an_event_gateway(end: &End) -> bool {
    match end.kind {
        ElementKind::Task { .. } => end.task().is_none_or(|task| task == Task::Receive || (task == Task::Plain && end.is_fresh())),
        ElementKind::Event { .. } => {
            (end.is_catching() || end.is_of_no_known_type()) && end.trigger().is_none_or(|trigger| is_waited_for(trigger, end))
        }
        ElementKind::Unknown => true,
        _ => false,
    }
}

fn is_waited_for(trigger: Trigger, end: &End) -> bool {
    match trigger {
        Trigger::Message | Trigger::Timer | Trigger::Signal | Trigger::Conditional | Trigger::Multiple => true,
        Trigger::None => end.is_fresh(),
        _ => false,
    }
}

fn event_gateway_mix(pair: &Pair<'_>) -> bool {
    let Some((from, to)) = pair.both().filter(|(from, _)| from.is_event_gateway()) else { return false };
    let targets: Vec<End> = pair.led_into(&from).chain([to]).collect();
    let is_message_event = |end: &End| end.is_catching() && end.trigger() == Some(Trigger::Message);
    targets.iter().any(|end| end.task() == Some(Task::Receive)) && targets.iter().any(is_message_event)
}
