//! Why BPMN forbids a flow: a fixed word for a program, and words for a person.

/// Why a flow is refused. The first fourteen are of a sequence flow, the others of a message flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    NotAFlowObject,
    IntoStart,
    OutOfEnd,
    EventSubprocess,
    CompensationActivity,
    IntoInstantiating,
    IntoAttachedEvent,
    OutOfAttachedCompensation,
    IntoCatchingLink,
    LinkBothWays,
    CrossesPool,
    CrossesSubprocess,
    EventGatewayTarget,
    EventGatewayMix,
    NotAMessageEnd,
    MessageOutOfStart,
    MessageIntoEnd,
    MessageDirection,
    EventWithoutMessage(Said),
    SamePool,
}

/// What the row that is to say Message is to the event: what starts it, or what comes of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Said {
    Trigger,
    Result,
}

impl Reason {
    /// The fixed word a program is told.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Reason::NotAFlowObject => "not_a_flow_object",
            Reason::IntoStart => "into_start",
            Reason::OutOfEnd => "out_of_end",
            Reason::EventSubprocess => "event_subprocess",
            Reason::CompensationActivity => "compensation_activity",
            Reason::IntoInstantiating => "into_instantiating",
            Reason::IntoAttachedEvent => "into_attached_event",
            Reason::OutOfAttachedCompensation => "out_of_attached_compensation",
            Reason::IntoCatchingLink => "into_catching_link",
            Reason::LinkBothWays => "link_both_ways",
            Reason::CrossesPool => "crosses_pool",
            Reason::CrossesSubprocess => "crosses_subprocess",
            Reason::EventGatewayTarget => "event_gateway_target",
            Reason::EventGatewayMix => "event_gateway_mix",
            Reason::NotAMessageEnd => "not_a_message_end",
            Reason::MessageOutOfStart => "message_out_of_start",
            Reason::MessageIntoEnd => "message_into_end",
            Reason::MessageDirection => "message_direction",
            Reason::EventWithoutMessage(_) => "event_without_message",
            Reason::SamePool => "same_pool",
        }
    }

    /// The words a person reads.
    pub(crate) fn words(self) -> &'static str {
        match self {
            Reason::NotAFlowObject => {
                crate::said!(
                    "A sequence flow joins events, activities and gateways only. Use an association for data, a message or a note, and a message flow for a pool."
                )
            }
            Reason::IntoStart => crate::said!("No sequence flow leads into a start event."),
            Reason::OutOfEnd => {
                crate::said!(
                    "No sequence flow leaves an end event. For a message to another pool, set its result to Message and draw a message flow."
                )
            }
            Reason::EventSubprocess => crate::said!("An event sub-process has no sequence flow in or out. Its start event starts it."),
            Reason::CompensationActivity => {
                crate::said!("A compensation activity is outside the flow. Join it to its compensation event with an association.")
            }
            Reason::IntoInstantiating => crate::said!("This shape starts the process, so no sequence flow leads into it."),
            Reason::IntoAttachedEvent => crate::said!("No sequence flow leads into an event on an activity's edge."),
            Reason::OutOfAttachedCompensation => crate::said!("Only an association leaves a compensation event on an activity's edge."),
            Reason::IntoCatchingLink => crate::said!("No sequence flow leads into a catching link event."),
            Reason::LinkBothWays => crate::said!("A link event has a sequence flow in or out, not both."),
            Reason::CrossesPool => crate::said!("A sequence flow stays inside one pool. Use a message flow between pools."),
            Reason::CrossesSubprocess => crate::said!("A sequence flow does not pass the edge of an expanded sub-process."),
            Reason::EventGatewayTarget => crate::said!("An event-based gateway leads to catching events and Receive tasks only."),
            Reason::EventGatewayMix => crate::said!("An event-based gateway leads to message events or to Receive tasks, not both."),
            Reason::NotAMessageEnd => crate::said!("A message flow joins pools, activities and message events only."),
            Reason::MessageOutOfStart => crate::said!("No message flow leaves a start event."),
            Reason::MessageIntoEnd => crate::said!("No message flow leads into an end event."),
            Reason::MessageDirection => crate::said!("A catching event receives messages and a throwing event sends them."),
            Reason::EventWithoutMessage(Said::Trigger) => crate::said!("Set the event's trigger to Message first, then draw the message flow."),
            Reason::EventWithoutMessage(Said::Result) => crate::said!("Set the event's result to Message first, then draw the message flow."),
            Reason::SamePool => crate::said!("A message flow joins two different pools. Use a sequence flow inside a pool."),
        }
    }
}
