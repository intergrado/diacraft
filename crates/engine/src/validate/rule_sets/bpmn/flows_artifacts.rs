//! The rules about flows, associations, data and messages.
//!
//! A flow is in the containers that its own ties name, so the rules about pools and sub-processes ask the flow itself where it is.

use super::Row;
use super::words::{
    Flow, activity, all, all_glued, both_ends, conditional_out, count, data, depth, depth_less_edges, either, filtered, flow, flows, flows_in,
    flows_out, for_compensation, glued_with, has_source_and_target, in_pool, is_a, none, one_shape_at_both_ends, some, trigger, where_it_holds,
};

pub(super) const RULES: &[Row] = &[
    Row {
        place: 1,
        name_u: "ImproperAssociation",
        category: "Association",
        words: "This association links two data or message shapes.",
        target: 0,
        filter: || flow(Flow::Association),
        test: || format!("{}<2", count(&filtered(&both_ends(), &data_or_message()))),
    },
    Row {
        place: 3,
        name_u: "SequenceFlowCrossingPoolBoundary",
        category: "Sequence Flow",
        words: "This sequence flow runs between different pools, or into a pool from outside.",
        target: 0,
        filter: || flow(Flow::Sequence),
        test: || either(&[in_pool(), none(&filtered(&both_ends(), &in_pool()))]),
    },
    Row {
        place: 4,
        name_u: "MessageFlowSamePool",
        category: "Message Flow",
        words: "Both ends of this message flow are in one pool.",
        target: 0,
        filter: || flow(Flow::Message),
        test: || not(&in_pool()),
    },
    Row {
        place: 12,
        name_u: "SequenceFlowCrossingSubProcessBoundary",
        category: "Sequence Flow",
        words: "This sequence flow crosses the edge of an expanded sub-process.",
        target: 0,
        filter: || flow(Flow::Sequence),
        test: ends_are_as_deep_as_the_flow,
    },
    Row {
        place: 41,
        name_u: "DataObjectNoAssociation",
        category: "Artifacts",
        words: "No association links this data object or data store.",
        target: 0,
        filter: data,
        test: || some(&flows(Flow::Association)),
    },
    Row {
        place: 42,
        name_u: "ImproperAssociation2",
        category: "Association",
        words: "This association links no data, message or note shape, and is not a compensation link.",
        target: 0,
        filter: || flow(Flow::Association),
        test: links_an_artifact_or_compensation,
    },
    Row {
        place: 44,
        name_u: "SameSourceAndTarget",
        category: "Sequence Flow, Message Flow",
        words: "This flow starts and ends on the same shape.",
        target: 0,
        filter: sequence_or_message,
        test: || not(&one_shape_at_both_ends()),
    },
    Row {
        place: 45,
        name_u: "NoTargetOrSource",
        category: "Sequence Flow, Message Flow",
        words: "An end of this flow is not glued to a shape.",
        target: 0,
        filter: sequence_or_message,
        test: has_source_and_target,
    },
    Row {
        place: 46,
        name_u: "NoTargetOrSourceAssociation",
        category: "Association",
        words: "An end of this association is not glued to a shape.",
        target: 0,
        filter: || flow(Flow::Association),
        test: has_source_and_target,
    },
    Row {
        place: 47,
        name_u: "SequenceFlowBetweenNonFlowObjects",
        category: "Sequence Flow",
        words: "A sequence flow is glued to this shape, which takes no part in the flow.",
        target: 0,
        filter: || either(&[note_data_group_or_lane(), is_a("Pool"), is_a("Message")]),
        test: || none(&flows(Flow::Sequence)),
    },
    Row {
        place: 48,
        name_u: "ImproperMessageFlowConnection",
        category: "Message Flow",
        words: "A message flow is glued to this shape, which cannot send or receive messages.",
        target: 0,
        filter: || either(&[is_a("Gateway"), note_data_group_or_lane()]),
        test: || none(&flows(Flow::Message)),
    },
    Row {
        place: 60,
        name_u: "ImproperConditionalSequenceFlow",
        category: "Events",
        words: "A conditional flow leaves this event.",
        target: 0,
        filter: || is_a("Event"),
        test: || none(&conditional_out()),
    },
    Row {
        place: 72,
        name_u: super::MESSAGE_RULE,
        category: "Messages",
        words: "This message needs an association, or a place on a message flow's middle, and no other link.",
        target: 0,
        filter: || is_a("Message"),
        test: message_is_linked_as_a_message_may_be,
    },
];

fn not(condition: &str) -> String {
    format!("NOT({condition})")
}

fn sequence_or_message() -> String {
    either(&[flow(Flow::Sequence), flow(Flow::Message)])
}

fn data_or_message() -> String {
    either(&[data(), is_a("Message")])
}

/// A note, data, a group or a lane, which neither a sequence flow nor a message flow may be glued to.
fn note_data_group_or_lane() -> String {
    either(&[is_a("Text Annotation"), data(), is_a("Group"), is_a("Swimlane")])
}

/// No end of the flow is where a flow as deep as this one does not reach. **The depths 0, 1 and 2 are asked one by one and a deeper flow passes**. At depth 1 an end at the top
/// level passes too.
fn ends_are_as_deep_as_the_flow() -> String {
    let end = depth_less_edges();
    let out_of_reach = [format!("{end}<>0"), format!("{end}>1"), either(&[format!("{end}>2"), format!("{end}=0")])];
    let asked = out_of_reach.iter().enumerate().rev();
    asked.fold("TRUE".to_owned(), |deeper, (level, out)| format!("IF({}={level},{},{deeper})", depth(), none(&filtered(&both_ends(), out))))
}

/// An end of the association is data, a message or a note, or it links an event of compensation and an activity for compensation, whichever is first.
fn links_an_artifact_or_compensation() -> String {
    let an_end = |inner: &str| some(&filtered(&both_ends(), inner));
    let event = all(&[is_a("Event"), trigger("Compensation")]);
    let compensates = where_it_holds(&activity(), &for_compensation());
    either(&[an_end(&either(&[data_or_message(), is_a("Text Annotation")])), all(&[an_end(&event), an_end(&compensates)])])
}

/// Its four clauses: a connector is glued to the message or the message to a connector's own point, no two-dimensional shape is glued to it or it to one, each of those connectors is a
/// message flow or an association, and no message flow has its begin or its end on it. **The connectors of the two kinds are counted against all of them**: a connector of no kind lacks the row,
/// so no condition that names it is true of it.
fn message_is_linked_as_a_message_may_be() -> String {
    let of_a_kind = filtered(&all_glued(), &either(&[flow(Flow::Message), flow(Flow::Association)]));
    all(&[
        some(&all_glued()),
        none(&glued_with()),
        format!("{}={}", count(&of_a_kind), count(&all_glued())),
        none(&flows_in(Flow::Message)),
        none(&flows_out(Flow::Message)),
    ])
}
