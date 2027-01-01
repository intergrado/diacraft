//! The rules about start events and end events: the process or the sub-process they belong to, the flows glued to them, and their triggers and results.
//!
//! **A test says what passes**: a rule raises an issue where its filter holds and its test does not. An event is of the page's top level when it stands in no expanded sub-process, whatever pool
//! it is in, and one on a sub-process's edge stands in that sub-process.

use super::Row;
use super::words::{
    Flow, all, attached_to_expanded, count, depth, either, end, event_sub_process, expanded, flows_in, flows_out, members, none, on_edge_of, on_page,
    parents, row_on, some, start, start_interrupting, start_non_interrupting, task, trigger, where_it_holds,
};

pub(super) const RULES: &[Row] = &[
    Row {
        place: 5,
        name_u: "StartEventTarget",
        category: "Start Events",
        words: "A sequence flow leads into this start event.",
        target: 0,
        filter: start,
        test: || either(&[none(&flows_in(Flow::Sequence)), some(&on_edge_of(&expanded()))]),
    },
    Row {
        place: 6,
        name_u: "MissingEndEvent",
        category: "End Events",
        words: "This page's top-level process has a start event and no end event.",
        target: 1,
        filter: || at_the_top_level(&start()),
        test: || at_the_top_level(&end()),
    },
    Row {
        place: 7,
        name_u: "MissingEndEventInTask",
        category: "End Events",
        words: "This sub-process has a start event inside it and no end event.",
        target: 0,
        filter: expanded,
        test: || no_event_without_its_other(&start(), &end(), &on_no_edge()),
    },
    Row {
        place: 8,
        name_u: "MissingEndEventOnBoundary",
        category: "End Events",
        words: "A start event sits on this sub-process's edge and no end event does.",
        target: 0,
        filter: expanded,
        test: || no_event_without_its_other(&start(), &end(), &on_an_edge()),
    },
    Row {
        place: 9,
        name_u: "MissingStartEvent",
        category: "Start Events",
        words: "This page's top-level process has an end event and no start event.",
        target: 1,
        filter: || at_the_top_level(&end()),
        // A task that the notation calls Instantiating Receive starts the process too.
        test: || either(&[start(), task("Instantiating Receive")].map(|begins| at_the_top_level(&begins))),
    },
    Row {
        place: 10,
        name_u: "MissingStartEventInTask",
        category: "Start Events",
        words: "This sub-process has an end event inside it and no start event.",
        target: 0,
        filter: expanded,
        test: || no_event_without_its_other(&end(), &start(), &on_no_edge()),
    },
    Row {
        place: 11,
        name_u: "MissingStartEventOnBoundary",
        category: "Start Events",
        words: "An end event sits on this sub-process's edge and no start event does.",
        target: 0,
        filter: expanded,
        test: || no_event_without_its_other(&end(), &start(), &on_an_edge()),
    },
    Row {
        place: 18,
        name_u: "NoSequenceFlowFromStartEvent",
        category: "Start Events",
        words: "No sequence flow leaves this start event.",
        target: 0,
        filter: start,
        test: || some(&flows_out(Flow::Sequence)),
    },
    Row {
        place: 22,
        name_u: "NoSequenceFlowToEndEvent",
        category: "End Events",
        words: "No sequence flow comes into this end event.",
        target: 0,
        filter: end,
        test: || some(&flows_in(Flow::Sequence)),
    },
    Row {
        place: 29,
        name_u: "CancelButNoTransaction",
        category: "End Events",
        words: "This cancel end event is not inside a transaction.",
        target: 0,
        filter: || all(&[end(), trigger("Cancel")]),
        test: || all(&[some(&parents(&transaction())), none(&on_edge_of(&transaction()))]),
    },
    // An end event glued to a task is not let off, as an intermediate event is.
    Row {
        place: 30,
        name_u: "SequenceFlowFromEndEvent",
        category: "End Events",
        words: "A sequence flow leaves this end event.",
        target: 0,
        filter: end,
        test: || either(&[none(&flows_out(Flow::Sequence)), attached_to_expanded()]),
    },
    Row {
        place: 49,
        name_u: "MessageFlowToStartEvent",
        category: "Start Events",
        words: "A message flow comes into this start event, whose trigger is not Message or Multiple.",
        target: 0,
        filter: start,
        test: || either(&[none(&flows_in(Flow::Message)), message_or_multiple()]),
    },
    Row {
        place: 50,
        name_u: "MessageFlowFromStartEvent",
        category: "Start Events",
        words: "A message flow leaves this start event.",
        target: 0,
        filter: start,
        test: || none(&flows_out(Flow::Message)),
    },
    Row {
        place: 55,
        name_u: "MessageFlowToEndEvent",
        category: "End Events",
        words: "A message flow comes into this end event.",
        target: 0,
        filter: end,
        test: || none(&flows_in(Flow::Message)),
    },
    Row {
        place: 56,
        name_u: "MessageFlowFromEndEvent",
        category: "End Events",
        words: "A message flow leaves this end event, whose result is not Message or Multiple.",
        target: 0,
        filter: end,
        test: || either(&[none(&flows_out(Flow::Message)), message_or_multiple()]),
    },
    Row {
        place: 57,
        name_u: "TooManyIncomingMessageFlows",
        category: "Start Events",
        words: "Several message flows come into this start event, whose trigger is not Multiple.",
        target: 0,
        filter: start,
        test: || either(&[format!("{}<=1", count(&flows_in(Flow::Message))), trigger("Multiple")]),
    },
    // An event of any type counts, nested ones too, and a Timer or a Parallel Multiple trigger is not among them.
    Row {
        place: 64,
        name_u: "StartEventTriggerOfEventSubProcess",
        category: "Start Events",
        words: "This event sub-process does not hold exactly one event with a trigger it may start on.",
        target: 0,
        filter: event_sub_process,
        test: || {
            let triggers = ["Compensation", "Conditional", "Error", "Escalation", "Message", "Multiple", "Signal"];
            holds_one(&either(&triggers.map(trigger)))
        },
    },
    Row {
        place: 65,
        name_u: "OneStartEventForEventSubProcess",
        category: "Start Events",
        words: "This event sub-process does not hold exactly one start event.",
        target: 0,
        filter: event_sub_process,
        test: || holds_one(&start()),
    },
    // Any expanded sub-process will do, and an event that does not interrupt is not looked at.
    Row {
        place: 66,
        name_u: "CompensationStartEventNotForTopLevelProcess",
        category: "Start Events",
        words: "This compensation start event stands in the top-level process.",
        target: 0,
        filter: || all(&[start_interrupting(), trigger("Compensation")]),
        test: || some(&parents(&expanded())),
    },
    // An event sub-process at any depth round the event will do.
    Row {
        place: 76,
        name_u: "NoninterruptingStartEvents",
        category: "Start Events",
        words: "This non-interrupting start event is not inside an event sub-process.",
        target: 0,
        filter: start_non_interrupting,
        test: || some(&parents(&event_sub_process())),
    },
];

/// How deep the deepest sub-process is whose own events the rules look at.
const DEEPEST: u32 = 2;

/// The page holds a shape that `kind` is true of at its top level.
fn at_the_top_level(kind: &str) -> String {
    some(&on_page(&where_it_holds(kind, &format!("{}=0", depth()))))
}

/// The sub-process does not hold an event that `there` is true of while it holds none that `missing` is true of. Only the events that stand directly in it count, and of them those that `place` is
/// true of.
///
/// An expression has no word for the sub-process directly round an event. Of all that a sub-process holds, the events directly in it are those one deeper than itself, so its depth is tried from 0
/// to [`DEEPEST`]. One that is deeper passes.
fn no_event_without_its_other(there: &str, missing: &str, place: &str) -> String {
    let events = |kind: &str, level: u32| members(&where_it_holds(kind, &all(&[format!("{}={level}", depth()), place.to_owned()])));
    let alone = |level: u32| where_it_holds(&some(&events(there, level)), &none(&events(missing, level)));
    let at_depths = (0..=DEEPEST).rev().fold("FALSE".to_owned(), |deeper, own| format!("IF({}={own},{},{deeper})", depth(), alone(own + 1)));
    format!("NOT({at_depths})")
}

/// The event is on the edge of an expanded sub-process, which is the one it stands directly in.
fn on_an_edge() -> String {
    some(&on_edge_of(&expanded()))
}

/// The event is on the edge of no expanded sub-process.
fn on_no_edge() -> String {
    none(&on_edge_of(&expanded()))
}

/// The container is a transaction by its transaction row, whatever its boundary row says.
fn transaction() -> String {
    where_it_holds(&expanded(), &row_on("BpmnIsATransaction"))
}

/// The event's trigger or result is one that a message flow may come to or start from.
fn message_or_multiple() -> String {
    either(&["Message", "Multiple"].map(trigger))
}

/// The sub-process holds exactly one shape that `inner` is true of, in it or in a sub-process inside it.
fn holds_one(inner: &str) -> String {
    format!("{}=1", count(&members(inner)))
}
