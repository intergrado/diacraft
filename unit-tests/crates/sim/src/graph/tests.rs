use super::Graph;
use crate::check::RefusalKind;
use crate::ids::Position;
use crate::test_support::{Draft, sub_process, task};
use crate::{FlowId, Gateway, Kind, NodeId, ProcessId, Trigger, Unsupported};

/// A change to a sound process, the kind of its refusal, and what the words say.
type Case = (&'static str, fn(&mut Draft), RefusalKind, &'static str);

fn graph(draft: &Draft) -> Graph {
    Graph::new(&draft.model).unwrap()
}

fn signal(name: &str) -> Trigger {
    Trigger::Signal(name.to_owned())
}

fn link(name: &str) -> Trigger {
    Trigger::Link(name.to_owned())
}

fn on(on: NodeId, trigger: Trigger) -> Kind {
    Kind::Boundary { on, trigger, interrupts: true }
}

#[test]
fn neighbours_stand_in_the_order_of_the_model() {
    let mut draft = Draft::new();
    let pay = draft.node("Pay", sub_process());
    let [split, a, b, c] = ["Split", "A", "B", "C"].map(|name| draft.inside(pay, name, Kind::Gateway(Gateway::Parallel)));
    let late = draft.node("Late", on(pay, Trigger::Timer));
    let wrong = draft.node("Wrong", on(pay, Trigger::Error));
    let flows = [(split, c), (a, b), (split, a), (split, c)].map(|(from, to)| draft.flow(from, to));
    let graph = graph(&draft);
    assert_eq!(graph.outgoing(split), [flows[0], flows[2], flows[3]]);
    assert_eq!(graph.incoming(c), [flows[0], flows[3]]);
    assert_eq!(graph.incoming(split), []);
    assert_eq!(graph.children(Some(pay)), [split, a, b, c]);
    assert_eq!(graph.children(None), [pay, late, wrong]);
    assert_eq!(graph.boundaries(pay), [late, wrong]);
    assert_eq!(graph.boundaries(a), []);
    assert_eq!((graph.outgoing(NodeId(99)), graph.children(Some(NodeId(u32::MAX)))), (&[][..], &[][..]));
}

#[test]
fn a_process_begins_at_start_events_and_at_activities_that_nothing_leads_to() {
    let mut draft = Draft::new();
    let other = draft.process("Billing");
    let start = draft.node("Start", Kind::Start(Trigger::None));
    let first = draft.node("First", task());
    let second = draft.node("Second", task());
    let deeper = draft.node("Deeper", sub_process());
    draft.node("Gateway", Kind::Gateway(Gateway::Parallel));
    draft.node("Catch", Kind::Catch(Trigger::Message));
    draft.node("Late", on(first, Trigger::Timer));
    let billing = draft.put(other, None, "Bill", Kind::Start(Trigger::Message));
    draft.flow(first, second);
    assert_eq!(graph(&draft).entries(None), [start, first, deeper, billing]);
}

#[test]
fn a_sub_process_begins_at_its_start_events_alone_when_it_has_one() {
    let mut draft = Draft::new();
    let pay = draft.node("Pay", sub_process());
    draft.inside(pay, "Task", task());
    let start = draft.inside(pay, "Start", Kind::Start(Trigger::None));
    let again = draft.inside(pay, "Again", Kind::Start(Trigger::None));
    assert_eq!(graph(&draft).entries(Some(pay)), [start, again]);
}

/// Neither an event on an edge nor one that catches a link gets a token, whether something throws that link or not.
#[test]
fn a_sub_process_without_a_start_event_begins_where_nothing_leads() {
    let mut draft = Draft::new();
    let pay = draft.node("Pay", sub_process());
    let split = draft.inside(pay, "Split", Kind::Gateway(Gateway::Parallel));
    let work = draft.inside(pay, "Work", task());
    let after = draft.inside(pay, "After", task());
    draft.inside(pay, "Late", on(after, Trigger::Timer));
    draft.inside(pay, "Over", Kind::Throw(link("over")));
    draft.inside(pay, "Here", Kind::Catch(link("over")));
    draft.inside(pay, "Alone", Kind::Catch(link("nobody")));
    draft.flow(work, after);
    let over = NodeId(5);
    assert_eq!(graph(&draft).entries(Some(pay)), [split, work, over]);
}

#[test]
fn a_token_tells_the_targets_of_its_message_flows_and_all_who_wait_for_its_signal() {
    let mut draft = Draft::new();
    let other = draft.process("Billing");
    let ask = draft.node("Ask", task());
    let shout = draft.node("Shout", Kind::Throw(signal("late")));
    let end = draft.node("End", Kind::End(signal("late")));
    let both = draft.node("Both", Kind::Throw(signal("late")));
    let unheard = draft.node("Unheard", Kind::Throw(signal("early")));
    let begin = draft.put(other, None, "Begin", Kind::Start(signal("late")));
    let wait = draft.put(other, None, "Wait", Kind::Catch(signal("late")));
    let edge = draft.node("Edge", on(ask, signal("late")));
    let deaf = draft.put(other, None, "Deaf", Kind::Catch(signal("LATE")));
    draft.message(ask, wait);
    draft.message(both, ask);
    draft.message(ask, begin);
    let graph = graph(&draft);
    assert_eq!(graph.sends_to(ask), [wait, begin]);
    assert_eq!(graph.sends_to(shout), [begin, wait, edge]);
    assert_eq!(graph.sends_to(end), [begin, wait, edge]);
    assert_eq!(graph.sends_to(both), [ask, begin, wait, edge]);
    assert_eq!((graph.sends_to(unheard), graph.sends_to(wait)), (&[][..], &[][..]));
    // The targets of the message flows stand first.
    assert_eq!([ask, shout, both, unheard].map(|node| graph.messages_of(node)), [2, 0, 1, 0]);
    for (node, has) in [(ask, true), (begin, true), (wait, true), (edge, true), (deaf, false), (shout, false)] {
        assert_eq!(graph.has_sender(node), has, "{node:?}");
    }
}

/// The error in `Inner` goes to the nearest sub-process around it that takes it, and both error events there count as taken.
#[test]
fn an_error_event_takes_the_errors_from_inside_that_none_nearer_takes() {
    let mut draft = Draft::new();
    let outer = draft.node("Outer", sub_process());
    let middle = draft.inside(outer, "Middle", sub_process());
    let inner = draft.inside(middle, "Inner", sub_process());
    draft.inside(inner, "Failed", Kind::End(Trigger::Error));
    let [first, second] = [(); 2].map(|()| draft.inside(outer, "Near", on(middle, Trigger::Error)));
    let (far, timer) = (draft.node("Far", on(outer, Trigger::Error)), draft.inside(middle, "Late", on(inner, Trigger::Timer)));
    let takes = |draft: &Draft| [first, second, far, timer].map(|event| graph(draft).takes_error(event));
    assert_eq!(takes(&draft), [true, true, false, false]);
    draft.inside(outer, "Failed", Kind::End(Trigger::Error));
    assert_eq!(takes(&draft), [true, true, true, false]);
    assert!(!graph(&draft).has_sender(first));
}

#[test]
fn a_signal_that_nothing_throws_has_no_sender() {
    let mut draft = Draft::new();
    let wait = draft.node("Wait", Kind::Catch(signal("late")));
    draft.node("Caught, not thrown", Kind::Start(signal("late")));
    assert!(!graph(&draft).has_sender(wait));
}

#[test]
fn an_element_is_no_sender_to_itself() {
    let mut draft = Draft::new();
    let [ask, answer] = ["Ask", "Answer"].map(|name| draft.node(name, task()));
    draft.message(ask, ask);
    draft.message(ask, answer);
    let graph = graph(&draft);
    assert_eq!((graph.has_sender(ask), graph.has_sender(answer)), (false, true));
}

#[test]
fn a_link_leads_to_the_one_event_of_its_name_in_its_scope() {
    let mut draft = Draft::new();
    let other = draft.process("Billing");
    let pay = draft.node("Pay", sub_process());
    let jump = draft.node("Jump", Kind::Throw(link("a")));
    let land = draft.node("Land", Kind::Catch(link("a")));
    draft.inside(pay, "Inside", Kind::Catch(link("a")));
    draft.put(other, None, "Elsewhere", Kind::Catch(link("a")));
    let lost = draft.inside(pay, "Lost", Kind::Throw(link("b")));
    let torn = draft.node("Torn", Kind::Throw(link("c")));
    let [left, right] = ["Left", "Right"].map(|name| draft.node(name, Kind::Catch(link("c"))));
    let graph = graph(&draft);
    assert_eq!(graph.link_target(jump), Some(land));
    assert_eq!((graph.link_target(lost), graph.link_catchers(lost)), (None, &[][..]));
    assert_eq!((graph.link_target(torn), graph.link_catchers(torn)), (None, &[left, right][..]));
    assert_eq!(graph.link_target(land), None);
}

/// The process of the cases: `Pay` (0) holds `Work` (1), then `Check` (2) and `Done` (3) at the top level.
fn sample() -> Draft {
    let mut draft = Draft::new();
    let pay = draft.node("Pay", sub_process());
    draft.inside(pay, "Work", task());
    let check = draft.node("Check", task());
    let done = draft.node("Done", Kind::End(Trigger::None));
    draft.flow(pay, check);
    draft.flow(check, done);
    draft
}

#[test]
fn a_broken_reference_is_refused_in_words() {
    const CASES: [Case; 13] = [
        ("process", |d| d.model.nodes[2].process = ProcessId(1), RefusalKind::Missing, "an element names a process that is not there"),
        ("parent", |d| d.model.nodes[2].parent = Some(NodeId(4)), RefusalKind::Missing, "an element names a sub-process that is not there"),
        ("host", |d| d.model.nodes[3].kind = on(NodeId(4), Trigger::Timer), RefusalKind::Missing, "an event names an activity that is not there"),
        ("flow from", |d| d.model.flows[0].from = NodeId(4), RefusalKind::Missing, "a sequence flow names an element that is not there"),
        ("flow to", |d| d.model.flows[1].to = NodeId(u32::MAX), RefusalKind::Missing, "a sequence flow names an element that is not there"),
        ("message", |d| d.message(NodeId(0), NodeId(4)), RefusalKind::Missing, "a message flow names an element that is not there"),
        ("in a task", |d| d.model.nodes[3].parent = Some(NodeId(2)), RefusalKind::Parent, "an element stands in something that is no sub-process"),
        (
            "process of the parent",
            |d| d.model.nodes[1].process = d.process("Billing"),
            RefusalKind::Parent,
            "an element stands in a sub-process of another process",
        ),
        ("in itself", |d| d.model.nodes[0].parent = Some(NodeId(0)), RefusalKind::Circle, "its sub-processes stand in each other in a circle"),
        (
            "into a sub-process",
            |d| d.model.flows[1].to = NodeId(1),
            RefusalKind::Crossing,
            "a sequence flow leads from one process or sub-process into another",
        ),
        (
            "into another pool",
            |d| d.model.nodes[3].process = d.process("Billing"),
            RefusalKind::Crossing,
            "a sequence flow leads from one process or sub-process into another",
        ),
        (
            "on an event",
            |d| d.model.nodes[2].kind = on(NodeId(3), Trigger::Timer),
            RefusalKind::Boundary,
            "an event stands on the edge of something that is no activity",
        ),
        (
            "on an activity elsewhere",
            |d| d.model.nodes[3].kind = on(NodeId(1), Trigger::Timer),
            RefusalKind::Boundary,
            "an event stands on the edge of an activity of another process or sub-process",
        ),
    ];
    assert!(Graph::new(&sample().model).is_ok());
    for (name, change, kind, words) in CASES {
        let mut draft = sample();
        change(&mut draft);
        let refusal = Graph::new(&draft.model).unwrap_err();
        assert_eq!((refusal.kind, refusal.words), (kind, format!("This process cannot be simulated: {words}.")), "{name}");
    }
}

#[test]
fn a_circle_of_parents_ends() {
    let mut draft = sample();
    let first = draft.node("Ring", sub_process());
    let mut last = first;
    for _ in 0..100 {
        last = draft.inside(last, "Ring", sub_process());
    }
    draft.model.nodes[first.at()].parent = Some(last);
    assert_eq!(Graph::new(&draft.model).unwrap_err().kind, RefusalKind::Circle);
}

/// The check has to name them, so the graph takes them with what stands in them and on their edge.
#[test]
fn a_kind_that_does_not_run_may_hold_elements_and_have_events_on_its_edge() {
    let mut draft = Draft::new();
    for kind in [Unsupported::SeveralInstances, Unsupported::Transaction, Unsupported::AdHoc, Unsupported::EventSubProcess] {
        let whole = draft.node("Whole", Kind::Unsupported(kind));
        let part = draft.inside(whole, "Part", task());
        let edge = draft.node("Edge", on(whole, Trigger::Timer));
        let graph = graph(&draft);
        assert_eq!((graph.children(Some(whole)), graph.boundaries(whole)), (&[part][..], &[edge][..]), "{kind:?}");
    }
    let gateway = draft.node("Gateway", Kind::Unsupported(Unsupported::ComplexGateway));
    draft.node("Edge", on(gateway, Trigger::Timer));
    assert_eq!(Graph::new(&draft.model).unwrap_err().kind, RefusalKind::Boundary);
}

#[test]
fn an_empty_model_has_an_empty_graph() {
    let graph = graph(&Draft::new());
    assert_eq!((graph.entries(None), graph.outgoing(NodeId(0))), (&[][..], &[][..] as &[FlowId]));
}
