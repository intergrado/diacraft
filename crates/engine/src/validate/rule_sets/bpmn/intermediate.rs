//! The rules about intermediate events: the flows that go out and come in, link events, what is attached and what is not, and messages.
//!
//! **A test says what passes**: a rule raises an issue where its filter holds and its test does not. **Attached** is on the edge of an expanded sub-process, or glued to a task or a collapsed
//! sub-process: an event glued to an expanded sub-process is free here.

use super::Row;
use super::words::{
    Flow, all, asked_where, attached, attached_to_transaction, catching, count, either, flows_in, flows_out, intermediate_non_interrupting,
    needed_where_events_are_used, none, other_trigger, throwing, trigger, where_it_holds,
};

pub(super) const RULES: &[Row] = &[
    Row {
        place: 16,
        name_u: "WrongNumberOfOutgoingSequenceFlows",
        category: "Intermediate Events",
        words: "This intermediate event does not have exactly one sequence flow going out.",
        target: 0,
        filter: || all(&[catching(), other_trigger(&["Compensation"])]),
        test: || exactly_one(&flows_out(Flow::Sequence)),
    },
    Row {
        place: 17,
        name_u: "WrongNumberOfOutgoingSequenceFlows2",
        category: "Intermediate Events",
        words: "This throwing event does not have exactly one sequence flow going out.",
        target: 0,
        filter: || all(&[throwing(), other_trigger(&["Link"])]),
        test: || exactly_one(&flows_out(Flow::Sequence)),
    },
    Row {
        place: 26,
        name_u: "WrongNumberOfOutgoingSequenceFlows3",
        category: "Intermediate Events",
        words: "This non-interrupting event does not have exactly one sequence flow going out.",
        target: 0,
        filter: intermediate_non_interrupting,
        test: || exactly_one(&flows_out(Flow::Sequence)),
    },
    Row {
        place: 27,
        name_u: "CompensationOutgoingFlow",
        category: "Intermediate Events",
        words: "A sequence flow leaves this attached compensation event.",
        target: 0,
        filter: || all(&[catching(), trigger("Compensation")]),
        test: || none_where_attached(&flows_out(Flow::Sequence)),
    },
    Row {
        place: 20,
        name_u: "SequenceFlowToEvents",
        category: "Intermediate Events",
        words: "No sequence flow comes into this intermediate event.",
        target: 0,
        filter: || {
            let waits = all(&[catching(), other_trigger(&["Link", "None", "Compensation", "Error", "Cancel"])]);
            where_it_holds(&waits, &free())
        },
        test: || needed_where_events_are_used(&flows_in(Flow::Sequence)),
    },
    Row {
        place: 21,
        name_u: "SequenceFlowToEvents2",
        category: "Intermediate Events",
        words: "No sequence flow comes into this throwing event.",
        target: 0,
        filter: || all(&[throwing(), other_trigger(&["None", "Compensation"])]),
        test: || needed_where_events_are_used(&flows_in(Flow::Sequence)),
    },
    Row {
        place: 23,
        name_u: "WrongNumberOfIncomingSequenceFlowsIntermediateThrowing",
        category: "Intermediate Events",
        words: "This throwing event does not have exactly one sequence flow coming in.",
        target: 0,
        filter: || all(&[throwing(), one_of(&["None", "Compensation"])]),
        test: || exactly_one(&flows_in(Flow::Sequence)),
    },
    Row {
        place: 24,
        name_u: "WrongNumberOfIncomingSequenceFlowsIntermediate1",
        category: "Intermediate Events",
        words: "This free compensation event does not have exactly one sequence flow coming in.",
        target: 0,
        filter: || all(&[catching(), trigger("Compensation")]),
        test: || asked_where(&free(), &exactly_one(&flows_in(Flow::Sequence))),
    },
    Row {
        place: 25,
        name_u: "WrongNumberOfIncomingSequenceFlowsIntermediate2",
        category: "Intermediate Events",
        words: "This plain intermediate event does not have exactly one sequence flow coming in.",
        target: 0,
        filter: || all(&[catching(), trigger("None")]),
        test: || exactly_one(&flows_in(Flow::Sequence)),
    },
    Row {
        place: 28,
        name_u: "SequenceFlowToBoundaryEvent",
        category: "Intermediate Events",
        words: "A sequence flow leads into this attached event.",
        target: 0,
        filter: || either(&[catching(), intermediate_non_interrupting()]),
        test: || none_where_attached(&flows_in(Flow::Sequence)),
    },
    Row {
        place: 32,
        name_u: "LinkTargetAndSource",
        category: "Intermediate Events",
        words: "This link event has sequence flows both in and out.",
        target: 0,
        filter: || all(&[either(&[catching(), throwing()]), trigger("Link")]),
        test: || either(&[flows_in(Flow::Sequence), flows_out(Flow::Sequence)].map(|flows| none(&flows))),
    },
    // A task or a collapsed sub-process may be the transaction too, and the row of the boundary is not read.
    Row {
        place: 2,
        name_u: "CancelOutsideOfTransaction",
        category: "Intermediate Events",
        words: "This cancel event is not attached to a transaction.",
        target: 0,
        filter: || all(&[catching(), trigger("Cancel")]),
        test: attached_to_transaction,
    },
    Row {
        place: 31,
        name_u: "LinkOrNoneOnBoundary",
        category: "Intermediate Events",
        words: "A plain or link event is attached to an activity.",
        target: 0,
        filter: || all(&[catching(), one_of(&["None", "Link"])]),
        test: free,
    },
    Row {
        place: 58,
        name_u: "IntermediateThrowingOnBoundary",
        category: "Intermediate Events",
        words: "This throwing event is attached to an activity.",
        target: 0,
        filter: throwing,
        test: free,
    },
    Row {
        place: 59,
        name_u: "IntermediateErrorOnBoundary",
        category: "Intermediate Events",
        words: "This error event is not attached to an activity.",
        target: 0,
        filter: || all(&[catching(), trigger("Error")]),
        test: attached,
    },
    Row {
        place: 67,
        name_u: "CompensationAttachedToBoundary",
        category: "Intermediate Events",
        words: "This compensation event is not attached to an activity.",
        target: 0,
        filter: || all(&[catching(), trigger("Compensation")]),
        test: attached,
    },
    Row {
        place: 51,
        name_u: "MessageFlowToIntermediateEvent",
        category: "Intermediate Events",
        words: "A message flow comes into this intermediate event, whose trigger is not Message or Multiple.",
        target: 0,
        filter: catching,
        test: || none_but_for_messages(&flows_in(Flow::Message)),
    },
    Row {
        place: 52,
        name_u: "MessageFlowFromIntermediateEvent",
        category: "Intermediate Events",
        words: "A message flow leaves this catching event.",
        target: 0,
        filter: catching,
        test: || none(&flows_out(Flow::Message)),
    },
    Row {
        place: 53,
        name_u: "MessageFlowToIntermediateThrowingEvent",
        category: "Intermediate Events",
        words: "A message flow comes into this throwing event.",
        target: 0,
        filter: throwing,
        test: || none(&flows_in(Flow::Message)),
    },
    Row {
        place: 54,
        name_u: "MessageFlowFromIntermediateThrowingEvent",
        category: "Intermediate Events",
        words: "A message flow leaves this throwing event, whose result is not Message or Multiple.",
        target: 0,
        filter: throwing,
        test: || none_but_for_messages(&flows_out(Flow::Message)),
    },
];

/// The set holds one flow, no more and no fewer.
fn exactly_one(flows: &str) -> String {
    format!("{}=1", count(flows))
}

/// The event's trigger or result is one of `words`.
fn one_of(words: &[&str]) -> String {
    let named: Vec<String> = words.iter().map(|word| trigger(word)).collect();
    either(&named)
}

/// The event is attached to no activity.
fn free() -> String {
    format!("NOT({})", attached())
}

/// The event is attached to no activity, or `flows` holds no flow.
fn none_where_attached(flows: &str) -> String {
    asked_where(&attached(), &none(flows))
}

/// `flows` holds no flow, or the event's trigger or result is one that messages come with.
fn none_but_for_messages(flows: &str) -> String {
    either(&[none(flows), one_of(&["Message", "Multiple"])])
}
