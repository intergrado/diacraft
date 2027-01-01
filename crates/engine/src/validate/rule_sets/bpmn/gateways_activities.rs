//! The rules about gateways and about activities: tasks and sub-processes.
//!
//! **A test says what passes**: a rule raises an issue where its filter holds and its test does not. Two rules that ask about the same fault both raise it, for each has a name of its own.

use super::Row;
use super::words::{
    Flow, Gateway, activity, ad_hoc, all, asked_where, begin_shapes, boundary, catching, conditional_out, connected_in, connected_out, count, either,
    end, end_shapes, expanded, filtered, flow, flows, flows_in, flows_out, for_compensation, gateway, glued_with, is_a, members,
    needed_where_events_are_used, none, on_page, other_trigger, some, start, task, throwing, trigger,
};

pub(super) const RULES: &[Row] = &[
    Row {
        place: 13,
        name_u: "SequenceFlowFromGateways",
        category: "Gateways",
        words: "This gateway has no sequence flow going out.",
        target: 0,
        filter: || is_a("Gateway"),
        test: || needed_where_events_are_used(&flows_out(Flow::Sequence)),
    },
    Row {
        place: 14,
        name_u: "SequenceFlowToGateways",
        category: "Gateways",
        words: "No sequence flow comes into this gateway.",
        target: 0,
        filter: || is_a("Gateway"),
        test: || needed_where_events_are_used(&flows_in(Flow::Sequence)),
    },
    Row {
        place: 36,
        name_u: "TooFewGates",
        category: "Gateways",
        words: "This gateway neither splits nor merges the flow.",
        target: 0,
        filter: || is_a("Gateway"),
        test: || either(&[flows_in(Flow::Sequence), flows_out(Flow::Sequence)].map(|flows| format!("{}>=2", count(&flows)))),
    },
    Row {
        place: 37,
        name_u: "InconsistentGateIndicator",
        category: "Gateways",
        words: "This page mixes exclusive gateways with and without the X marker.",
        target: 1,
        filter: || some(&on_page(&gateway(Gateway::ExclusiveDataWithMarker))),
        test: || none(&on_page(&gateway(Gateway::ExclusiveData))),
    },
    // The plain exclusive event gateway alone, and a throwing event passes as a catching one does.
    Row {
        place: 38,
        name_u: "InvalidGatewayTarget",
        category: "Gateways",
        words: "This flow from an event-based gateway does not lead to a receive task or to a message, timer or signal event.",
        target: 0,
        filter: || flow(Flow::Sequence),
        test: || {
            let waits = [task("Receive"), intermediate(&["Message", "Timer", "Signal"])].map(|waits| some(&filtered(&end_shapes(), &waits)));
            asked_where(&some(&filtered(&begin_shapes(), &gateway(Gateway::ExclusiveEvent))), &either(&waits))
        },
    },
    Row {
        place: 39,
        name_u: "InconsistentGatewayTargets",
        category: "Gateways",
        words: "This event-based gateway leads both to tasks and to message events.",
        target: 0,
        filter: || gateway(Gateway::ExclusiveEvent),
        test: || not_both_connected_out(&is_a("Task"), &intermediate(&["Message"])),
    },
    Row {
        place: 61,
        name_u: "ImproperConditionalSequenceFlow2",
        category: "Gateways",
        words: "A conditional flow leaves this parallel or complex gateway.",
        target: 0,
        filter: || either(&[Gateway::Parallel, Gateway::Complex].map(gateway)),
        test: || none(&conditional_out()),
    },
    Row {
        place: 62,
        name_u: "SequenceFlowNotConditional",
        category: "Gateways",
        words: "A conditional flow leaves this gateway.",
        target: 0,
        filter: || is_a("Gateway"),
        test: || none(&conditional_out()),
    },
    Row {
        place: 68,
        name_u: "EventGatewayTwoSequenceFlows",
        category: "Gateways",
        words: "This event-based gateway has fewer than two sequence flows going out.",
        target: 0,
        filter: || gateway(Gateway::EventBased),
        test: || format!("{}>=2", count(&flows_out(Flow::Sequence))),
    },
    Row {
        place: 69,
        name_u: "EventGatewayReceiveTasks",
        category: "Gateways",
        words: "An event is attached to this receive task, which follows an event-based gateway.",
        target: 0,
        filter: || task("Receive"),
        test: || asked_where(&some(&filtered(&connected_in(), &gateway(Gateway::EventBased))), &none(&filtered(&glued_with(), &catching()))),
    },
    Row {
        place: 71,
        name_u: "EventGatewayMessageIntermediateEvents",
        category: "Gateways",
        words: "This event-based gateway leads both to message events and to receive tasks.",
        target: 0,
        filter: || gateway(Gateway::EventBased),
        test: || not_both_connected_out(&all(&[catching(), trigger("Message")]), &task("Receive")),
    },
    Row {
        place: 15,
        name_u: "SequenceFlowFromActivities",
        category: "Activities",
        words: "This activity has no sequence flow going out.",
        target: 0,
        filter: closed_and_not_for_compensation,
        test: || needed_where_events_are_used(&flows_out(Flow::Sequence)),
    },
    Row {
        place: 19,
        name_u: "SequenceFlowToActivities",
        category: "Activities",
        words: "No sequence flow comes into this activity.",
        target: 0,
        filter: closed_and_not_for_compensation,
        test: || needed_where_events_are_used(&flows_in(Flow::Sequence)),
    },
    Row {
        place: 33,
        name_u: "ReceiveTaskOutgoingFlow",
        category: "Tasks",
        words: "A message flow leaves this receive task.",
        target: 0,
        filter: || task("Receive"),
        test: || none(&flows_out(Flow::Message)),
    },
    Row {
        place: 34,
        name_u: "SendIncomingMessageFlow",
        category: "Tasks",
        words: "A message flow comes into this send task.",
        target: 0,
        filter: || task("Send"),
        test: || none(&flows_in(Flow::Message)),
    },
    // Both types are read from the row of the task's type.
    Row {
        place: 35,
        name_u: "ScriptManualMessageFlow",
        category: "Tasks",
        words: "A message flow touches this script or manual task.",
        target: 0,
        filter: || either(&["Script", "Manual"].map(task)),
        test: || none_in_or_out(Flow::Message),
    },
    Row {
        place: 40,
        name_u: "OutgoingConditionalSequenceFlow",
        category: "Activities",
        words: "The only sequence flow leaving this activity is conditional.",
        target: 0,
        filter: activity,
        test: || either(&[none(&conditional_out()), format!("{}>=2", count(&flows_out(Flow::Sequence)))]),
    },
    Row {
        place: 43,
        name_u: "CompensationActivitySequenceFlow",
        category: "Activities",
        words: "A sequence flow touches this compensation activity.",
        target: 0,
        filter: || all(&[activity(), for_compensation()]),
        test: || none(&flows(Flow::Sequence)),
    },
    Row {
        place: 63,
        name_u: "EventSubProcessNoSequenceFlows",
        category: "Sequence Flow, Sub-Process",
        words: "A sequence flow touches this event sub-process.",
        target: 0,
        filter: || all(&[is_a("Collapsed Sub-Process"), boundary("Event")]),
        test: || none_in_or_out(Flow::Sequence),
    },
    // Its filter says all: every task it takes comes from an older stencil, so its test never passes. A task without the row is left out.
    Row {
        place: 70,
        name_u: "TaskBpmn12NotValid",
        category: "Tasks",
        words: "This task comes from an older BPMN stencil; replace it with a current Task.",
        target: 0,
        filter: || all(&[is_a("Task"), "User.visVersion<15".to_owned()]),
        test: || "FALSE".to_owned(),
    },
    Row {
        place: 73,
        name_u: "AdHocRequirements",
        category: "Sub-Process",
        words: "This ad hoc sub-process holds no task.",
        target: 0,
        filter: || all(&[expanded(), ad_hoc()]),
        test: || some(&members(&is_a("Task"))),
    },
    Row {
        place: 74,
        name_u: "AdHocLimitations",
        category: "Sub-Process",
        words: "This ad hoc sub-process holds a start or end event.",
        target: 0,
        filter: || all(&[expanded(), ad_hoc()]),
        test: || none(&members(&either(&[start(), end()]))),
    },
    // Nested members count too, so a proper event sub-process inside raises it.
    Row {
        place: 75,
        name_u: "StartEventsInSubProcesses",
        category: "Sub-Process",
        words: "A start event in this sub-process has a trigger.",
        target: 0,
        filter: || all(&[expanded(), boundary("Default")]),
        test: || none(&members(&all(&[start(), other_trigger(&["None"])]))),
    },
];

/// A catching or a throwing intermediate event whose trigger or result is one of `words`.
fn intermediate(words: &[&str]) -> String {
    let named: Vec<String> = words.iter().map(|word| trigger(word)).collect();
    all(&[either(&[catching(), throwing()]), either(&named)])
}

/// The shapes that the shape is connected to by the flows going out do not hold both one that `first` is true of and one that `second` is true of.
fn not_both_connected_out(first: &str, second: &str) -> String {
    format!("NOT({})", all(&[first, second].map(|inner| some(&filtered(&connected_out(), inner)))))
}

/// The shape can be for compensation, which only an activity can, and is not, and it is no expanded sub-process.
fn closed_and_not_for_compensation() -> String {
    all(&[for_compensation(), expanded()].map(|condition| format!("NOT({condition})")))
}

/// No flow of the kind `kind` comes into the shape, and none goes out.
fn none_in_or_out(kind: Flow) -> String {
    all(&[flows_in(kind), flows_out(kind)].map(|flows| none(&flows)))
}
