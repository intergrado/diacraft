//! The events and their definitions.

use super::model::{Key, Node, NodeKind, Position, Text, Trigger};
use super::part::Part;
use super::says::Says;
use super::writer::Writer;

/// Where an event stands in the flow, as the file says it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stand {
    Start,
    Catching,
    /// Attached to an activity.
    Boundary(Key),
    Throwing,
    End,
}

impl Writer<'_> {
    pub(super) fn event(&mut self, node: &Node) {
        let NodeKind::Event { position, triggers, is_parallel, attached_to } = &node.kind else { return };
        let common = &node.common;
        let has_trigger = definitions(triggers).next().is_some();
        let stand = stand(*position, *attached_to, has_trigger);
        let catches = catches(*position, attached_to.is_some(), has_trigger);
        // An event has data on one side alone.
        let other_side = if catches { &node.inputs } else { &node.outputs };
        if !other_side.is_empty() {
            return self.fault("data goes into an event that catches, or comes out of one that throws");
        }
        if node.default.is_some() {
            return self.fault("an event has a default flow");
        }
        let element = match stand {
            Stand::Start => "bpmn:startEvent",
            Stand::Catching => "bpmn:intermediateCatchEvent",
            Stand::Boundary(_) => "bpmn:boundaryEvent",
            Stand::Throwing => "bpmn:intermediateThrowEvent",
            Stand::End => "bpmn:endEvent",
        };
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            match (stand, position) {
                (Stand::Start, Position::StartNonInterrupting) => writer.out.attribute("isInterrupting", "false"),
                (Stand::Boundary(activity), _) => {
                    writer.refer("attachedToRef", (activity, Part::Itself));
                    if *position == Position::IntermediateNonInterrupting {
                        writer.out.attribute("cancelActivity", "false");
                    }
                }
                _ => {}
            }
            if catches && *is_parallel {
                writer.out.attribute("parallelMultiple", "true");
            }
        };
        self.model(element, (common.key, Part::Itself), Says::of(common), attributes, |writer| {
            writer.node_parts(common);
            writer.event_data(node, catches);
            for (at, trigger) in definitions(triggers).enumerate() {
                writer.definition(common.key, at, trigger, &common.name);
            }
        });
    }

    /// Writes the definition at `at` of the event `key`, whose name is `name`.
    fn definition(&mut self, key: Key, at: usize, trigger: Trigger, name: &Text) {
        let Some(element) = element_of(trigger) else { return };
        let place = (key, Part::Definition(at));
        if self.is_said(place) {
            return;
        }
        let attributes = |writer: &mut Self| {
            // The schema asks for the name of a link.
            if trigger == Trigger::Link {
                writer.out.again(|out| out.attribute("name", name));
            }
        };
        self.model(element, place, Says::default(), attributes, |writer| {
            // The schema asks for the condition, and a drawing has none.
            if trigger == Trigger::Conditional && !writer.has_kept(place, "bpmn:condition") {
                writer.out.begin("bpmn:condition");
                writer.out.attribute("xsi:type", "bpmn:tFormalExpression");
                writer.out.end();
            }
        });
    }
}

/// Whether an event waits for what starts it, so that data comes out of it and none goes in. `is_attached` says whether the file has the activity that it is attached to,
/// and `has_trigger` whether it has a definition.
pub fn catches(position: Position, is_attached: bool, has_trigger: bool) -> bool {
    match position {
        Position::Start | Position::StartNonInterrupting => true,
        // An intermediate event without a trigger is one that throws.
        Position::Intermediate | Position::IntermediateNonInterrupting => is_attached || has_trigger,
        Position::IntermediateThrowing | Position::End => false,
    }
}

/// The definitions of an event with these triggers. No trigger, and one that says no more than that there are several, is none.
pub(super) fn definitions(triggers: &[Trigger]) -> impl Iterator<Item = Trigger> + '_ {
    triggers.iter().copied().filter(|trigger| element_of(*trigger).is_some())
}

fn stand(position: Position, attached_to: Option<Key>, has_trigger: bool) -> Stand {
    match (position, attached_to) {
        (Position::Start | Position::StartNonInterrupting, _) => Stand::Start,
        (Position::Intermediate | Position::IntermediateNonInterrupting, Some(activity)) => Stand::Boundary(activity),
        (Position::Intermediate | Position::IntermediateNonInterrupting, None) if has_trigger => Stand::Catching,
        // An intermediate event without a trigger is one that throws.
        (Position::Intermediate | Position::IntermediateNonInterrupting | Position::IntermediateThrowing, _) => Stand::Throwing,
        (Position::End, _) => Stand::End,
    }
}

/// The activity that a boundary event is attached to: the one an intermediate event names. Any other event with one is written beside it.
pub(super) fn boundary_of(position: Position, attached_to: Option<Key>) -> Option<Key> {
    match stand(position, attached_to, false) {
        Stand::Boundary(activity) => Some(activity),
        Stand::Start | Stand::Catching | Stand::Throwing | Stand::End => None,
    }
}

/// The element of a definition. `None` for a trigger that has none.
pub(super) fn element_of(trigger: Trigger) -> Option<&'static str> {
    Some(match trigger {
        Trigger::Message => "bpmn:messageEventDefinition",
        Trigger::Timer => "bpmn:timerEventDefinition",
        Trigger::Error => "bpmn:errorEventDefinition",
        Trigger::Escalation => "bpmn:escalationEventDefinition",
        Trigger::Cancel => "bpmn:cancelEventDefinition",
        Trigger::Compensation => "bpmn:compensateEventDefinition",
        Trigger::Conditional => "bpmn:conditionalEventDefinition",
        Trigger::Link => "bpmn:linkEventDefinition",
        Trigger::Signal => "bpmn:signalEventDefinition",
        Trigger::Terminate => "bpmn:terminateEventDefinition",
        Trigger::None | Trigger::Multiple | Trigger::ParallelMultiple => return None,
    })
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/bpmn/src/write/event/kani_proofs.rs"]
mod kani_proofs;
