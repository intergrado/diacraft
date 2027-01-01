//! The DiaCraft BPMN Rule Set: DiaCraft's own checks of a BPMN drawing, each with the words and category of its row, section E. A rule's `ID` is the number
//! of that row, so that a drawing keeps its issues when a later release adds a rule. Code serves the two checks of sub-process pages and the rules that compare the things of a drawing with
//! each other ([`super::Served`]); the others are expressions.

use std::sync::Arc;

use diacraft_doc::{Rule, RuleSet};

use super::bpmn::words::{
    Flow, Gateway, all, attached, begin_shapes, boundary, catching, count, directly_in_event_sub_process, either, end_shapes, expanded, filtered,
    flow, flows, flows_in, flows_out, gateway, has_text, is_a, linked_for_compensation, none, some, start, task, throwing, trigger, where_it_holds,
};
use super::{DIACRAFT_BPMN_SET, ELEMENT_NOT_ALLOWED_RULE, ProcessRule, WITHOUT_PAGE_RULE, rule};

/// The name of the set.
const NAME: &str = "DiaCraft BPMN Rule Set";

/// The DiaCraft BPMN Rule Set, its rules in the order of their numbers.
#[must_use]
pub fn diacraft_bpmn() -> RuleSet {
    let mut rules = [
        pages(),
        flows_and_names(),
        attached_and_starts(),
        compensation(),
        links(),
        link_partners(),
        event_sub_processes(),
        gateways(),
        sub_process_pages(),
    ]
    .concat();
    rules.sort_by_key(|rule| rule.id);
    RuleSet {
        name: Arc::from(NAME),
        name_u: Arc::from(DIACRAFT_BPMN_SET),
        description: Arc::from("Finds what is doubled, left without a name or not allowed in a BPMN process, beyond the rules of BPMN 2.0."),
        enabled: true,
        hidden: Some(false),
        rules,
        ..RuleSet::default()
    }
}

/// The rules about the pages themselves, whose target is a page.
fn pages() -> Vec<Rule> {
    let mut rules = vec![
        coded(3, ProcessRule::PageWithoutName, "Diagram", "This page has no name."),
        coded(4, ProcessRule::DuplicatePageName, "Diagram", "Another page has this page's name."),
    ];
    rules.iter_mut().for_each(|rule| rule.target = 1);
    rules
}

/// The rules about what is drawn twice or has the name of another.
fn flows_and_names() -> Vec<Rule> {
    vec![
        coded(5, ProcessRule::DuplicateFlow, "Sequence Flow, Message Flow", "Another flow of this kind joins the same two shapes."),
        coded(6, ProcessRule::DuplicateLaneName, "Pools and Lanes", "Another lane of this pool has the same name."),
        coded(7, ProcessRule::DuplicatePhaseName, "Pools and Lanes", "Another phase of this pool has the same name."),
        coded(17, ProcessRule::DuplicatePoolName, "Pools and Lanes", "Another pool of this drawing has the same name."),
        coded(18, ProcessRule::DuplicateElementName, "Names", "Another element of this process has the same name."),
    ]
}

/// The rules about an event that may not be attached where it is, and about several plain starts.
fn attached_and_starts() -> Vec<Rule> {
    vec![
        coded(1, ProcessRule::BoundaryEventNotAllowed, "Intermediate Events", "This kind of event cannot be attached to this activity."),
        coded(16, ProcessRule::SeveralNoneStartEvents, "Start Events", "This process has more than one start event with no trigger."),
    ]
}

/// The rules about compensation events.
fn compensation() -> Vec<Rule> {
    let compensating = trigger("Compensation");
    vec![
        row(
            2,
            "CompensationWithoutAssociation",
            "Intermediate Events",
            "This compensation event is not linked to a compensation activity.",
            where_it_holds(&all(&[catching(), compensating.clone()]), &attached()),
            linked_for_compensation(),
        ),
        row(
            22,
            "CompensationStartOutsideEventSubProcess",
            "Start Events",
            "This compensation start event is not in an event sub-process.",
            all(&[start(), compensating]),
            directly_in_event_sub_process(),
        ),
    ]
}

/// The rules about link events.
fn links() -> Vec<Rule> {
    let linked = trigger("Link");
    vec![
        row(
            8,
            "LinkEventWithoutName",
            "Intermediate Events",
            "This link event has no name.",
            all(&[either(&[catching(), throwing()]), linked.clone()]),
            has_text(),
        ),
        row(
            10,
            "LinkCatchWithIncomingFlow",
            "Intermediate Events",
            "A sequence flow leads into this catching link event.",
            all(&[catching(), linked.clone()]),
            none(&flows_in(Flow::Sequence)),
        ),
        row(
            11,
            "LinkThrowWithOutgoingFlow",
            "Intermediate Events",
            "A sequence flow leaves this throwing link event.",
            all(&[throwing(), linked]),
            none(&flows_out(Flow::Sequence)),
        ),
    ]
}

/// The rules about a link event and the one it belongs to.
fn link_partners() -> Vec<Rule> {
    let category = "Intermediate Events";
    vec![
        coded(12, ProcessRule::DuplicateLinkCatch, category, "Another catching link event of this process has the same name."),
        coded(13, ProcessRule::LinkCatchWithoutThrow, category, "No throwing link event of this process has this event's name."),
        coded(14, ProcessRule::LinkThrowWithoutCatch, category, "No catching link event of this process has this event's name."),
    ]
}

/// The rule about an expanded event sub-process: the collapsed one is a rule of `BPMN 2.0`.
fn event_sub_processes() -> Vec<Rule> {
    vec![row(
        9,
        "ExpandedEventSubProcessFlow",
        "Sequence Flow, Sub-Process",
        "A sequence flow touches this event sub-process.",
        all(&[expanded(), boundary("Event")]),
        none(&flows(Flow::Sequence)),
    )]
}

/// The rules about gateways and about the flows out of them.
fn gateways() -> Vec<Rule> {
    vec![
        row(
            15,
            "MixedGateway",
            "Gateways",
            "This gateway both merges and splits the flow.",
            is_a("Gateway"),
            either(&[flows_in(Flow::Sequence), flows_out(Flow::Sequence)].map(|held| format!("{}<2", count(&held)))),
        ),
        row(
            21,
            "EventGatewayTarget",
            "Gateways",
            "This flow from an event-based gateway leads to an element that cannot wait for an event.",
            where_it_holds(&flow(Flow::Sequence), &some(&filtered(&begin_shapes(), &gateway(Gateway::EventBased)))),
            waits_at_its_end(),
        ),
    ]
}

/// The two checks of the pages that sub-processes lead to, which code serves.
fn sub_process_pages() -> Vec<Rule> {
    vec![
        row(19, ELEMENT_NOT_ALLOWED_RULE, "Sub-Process", "This element cannot stand here.", String::new(), String::new()),
        row(20, WITHOUT_PAGE_RULE, "Sub-Process", "This sub-process leads to no page.", String::new(), String::new()),
    ]
}

/// For a sequence flow out of an event-based gateway: its end is no throwing event. From a gateway that starts a process its end also waits for an event: a receive task, or a
/// catching event with a trigger that can be waited for. A loose end leads to nothing, which another rule says.
fn waits_at_its_end() -> String {
    let triggers = ["Message", "Timer", "Signal", "Conditional", "Multiple"].map(trigger);
    let waiting = [task("Receive"), all(&[catching(), either(&triggers)])].map(|waiting| some(&filtered(&end_shapes(), &waiting)));
    let instantiating = either(&[Gateway::ExclusiveInstantiate, Gateway::ParallelInstantiate].map(gateway));
    let from_instantiating = some(&filtered(&begin_shapes(), &instantiating));
    let allowed = either(&[vec![none(&end_shapes())], waiting.to_vec()].concat());
    all(&[none(&filtered(&end_shapes(), &throwing())), format!("IF({from_instantiating},{allowed},TRUE)")])
}

/// A rule about shapes that code serves, with the `ID` `id`, the number of its row. Its expressions are empty, so another program that checks the drawing works nothing out for it.
fn coded(id: u32, served: ProcessRule, category: &str, words: &str) -> Rule {
    row(id, served.name_u(), category, words, String::new(), String::new())
}

/// A rule about shapes with the `ID` `id`, the number of its row.
fn row(id: u32, name_u: &str, category: &str, words: &str, filter: String, test: String) -> Rule {
    Rule { id, ..rule(name_u, category, words, 0, filter, test) }
}
