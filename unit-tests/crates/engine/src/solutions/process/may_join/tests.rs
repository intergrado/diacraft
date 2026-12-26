//! What BPMN refuses, asked of pages made by commands. `every_pair` holds every kind against every other.

mod every_pair;
mod page;

use std::collections::BTreeSet;

use diacraft_bpmn::model::{Position, Repeats, Task, Trigger};
use serde_json::json;

use super::fresh::Fresh;
use super::*;
use crate::solutions::process::graph::ElementKind;
use page::{Page, asked, asked_of, at, attach, lead_to, write};

const SEQUENCE: FlowKind = FlowKind::Sequence;
const MESSAGE: FlowKind = FlowKind::Message;
const NEW_TASK: ElementKind = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: false };
const NEW_EVENT: ElementKind = ElementKind::Event { position: Position::Intermediate, trigger: Trigger::None };

/// The kind of a new flow between two elements, or the reason of its refusal, each as its fixed word.
fn chosen(graph: &ProcessGraph, from: Joined, to: Joined) -> Result<FlowKind, &'static str> {
    first_allowed(graph, from, to).map_err(|refusal| refusal.reason.word())
}

/// The place of the element whose shape is `shape`.
fn place_of(graph: &ProcessGraph, shape: u32) -> usize {
    let Joined::Element(place) = at(graph, shape) else { panic!("{shape} is no element") };
    place
}

/// A page with an expanded sub-process, a task inside it and one outside.
fn sub_process() -> (Page, [u32; 3]) {
    let mut page = Page::new();
    let sub_process = page.put("expanded-sub-process", 5.0, 5.0);
    let [inside, outside] = [page.put("task", 5.0, 5.0), page.put("task", 1.0, 1.0)];
    page.put_in(inside, sub_process);
    (page, [sub_process, inside, outside])
}

/// A page with two pools, each as its frame and its lane, and the tasks T and U in the first and V in the second.
fn two_pools() -> (Page, [[u32; 2]; 2], [u32; 3]) {
    let mut page = Page::new();
    let pools = [page.put_pool(9.0), page.put_pool(3.0)];
    let [[_, first], [_, second]] = pools;
    let tasks = [(3.0, 9.0, first), (5.0, 9.0, first), (5.0, 3.0, second)].map(|(x, y, lane)| {
        let task = page.put("task", x, y);
        page.put_in(task, lane);
        task
    });
    (page, pools, tasks)
}

#[test]
fn the_reasons_stand_in_the_order_of_the_spec_and_each_has_its_word() {
    let words = |rows: &[Row]| rows.iter().map(|row| (row.reason.word(), row.needs_both)).collect::<Vec<_>>();
    let of_sequence = [
        ("not_a_flow_object", false),
        ("into_start", false),
        ("out_of_end", false),
        ("event_subprocess", false),
        ("compensation_activity", false),
        ("into_instantiating", false),
        ("into_attached_event", false),
        ("out_of_attached_compensation", false),
        ("into_catching_link", false),
        ("link_both_ways", false),
        ("crosses_pool", true),
        ("crosses_subprocess", true),
        ("event_gateway_target", true),
        ("event_gateway_mix", true),
    ];
    let of_message = [
        ("not_a_message_end", false),
        ("message_out_of_start", false),
        ("message_into_end", false),
        ("message_direction", false),
        // A result and a trigger have words of their own.
        ("event_without_message", false),
        ("event_without_message", false),
        ("same_pool", true),
    ];
    assert_eq!(words(sequence::ROWS), of_sequence);
    assert_eq!(words(message::ROWS), of_message);
    let rows = || sequence::ROWS.iter().chain(message::ROWS);
    assert_eq!(rows().map(|row| row.reason.word()).collect::<BTreeSet<_>>().len(), 20);
    assert_eq!(rows().map(|row| row.reason.words()).collect::<BTreeSet<_>>().len(), 21);
}

/// And the refusal as a command tells it.
#[test]
fn nothing_leads_into_a_start_event_and_nothing_leaves_an_end_event() {
    let mut page = Page::new();
    let [start, task, end] = [("start-event", 1.0), ("task", 3.0), ("end-event", 5.0)].map(|(master, x)| page.put(master, x, 5.0));
    let graph = page.graph();
    assert_eq!(asked(&graph, SEQUENCE, task, start), "into_start");
    assert_eq!(asked(&graph, SEQUENCE, end, task), "out_of_end");
    assert_eq!(asked(&graph, SEQUENCE, start, end), "allowed");
    // Two rules forbid it, and the first is told.
    let refusal = may_join(&graph, SEQUENCE, at(&graph, end), at(&graph, start), None).unwrap_err();
    assert_eq!(refusal, Refusal { reason: Reason::IntoStart, kind: SEQUENCE, from: Some(end), to: Some(start) });
    assert_eq!(refusal.reason.words(), "No sequence flow leads into a start event.");
    let loose = may_join(&graph, SEQUENCE, at(&graph, end), Joined::Loose, None).unwrap_err();
    assert_eq!((loose.reason, loose.from, loose.to), (Reason::OutOfEnd, Some(end), None));
}

#[test]
fn a_flow_between_two_pools_is_a_message_flow() {
    let (mut page, [[_, lane], _], [t, u, v]) = two_pools();
    let [gateway, outside, other] = [("gateway", 5.0, 9.0), ("task", 5.0, 6.0), ("task", 2.0, 6.0)].map(|(master, x, y)| page.put(master, x, y));
    page.put_in(gateway, lane);
    let graph = page.graph();
    let choose = |from: u32, to: u32| chosen(&graph, at(&graph, from), at(&graph, to));
    assert_eq!((choose(t, u), choose(t, v)), (Ok(SEQUENCE), Ok(MESSAGE)));
    assert_eq!(choose(gateway, v), Err("crosses_pool"), "no message flow leaves a gateway");
    // What no frame holds is in one pool, the one without a boundary.
    assert_eq!([asked(&graph, SEQUENCE, t, outside), asked(&graph, MESSAGE, t, outside)], ["crosses_pool", "allowed"]);
    assert_eq!([asked(&graph, SEQUENCE, outside, other), asked(&graph, MESSAGE, outside, other)], ["allowed", "same_pool"]);
    // A new shape is in the pool of its source, whatever its place on the page.
    let beside = Fresh::beside(&graph, place_of(&graph, t), NEW_TASK);
    assert_eq!(chosen(&graph, at(&graph, t), Joined::Fresh(beside)), Ok(SEQUENCE));
    assert_eq!(chosen(&graph, at(&graph, t), Joined::Fresh(Fresh { pool: None, ..beside })), Ok(MESSAGE), "one that is put elsewhere");
}

#[test]
fn no_sequence_flow_passes_the_edge_of_an_expanded_sub_process() {
    let (page, [x, v, t]) = sub_process();
    let graph = page.graph();
    let answers = [(t, x), (x, t), (t, v), (v, t), (x, v)].map(|(from, to)| asked(&graph, SEQUENCE, from, to));
    assert_eq!(answers, ["allowed", "allowed", "crosses_subprocess", "crosses_subprocess", "crosses_subprocess"]);
    // A new shape stands where the flow leaves its source.
    let beside = Fresh::beside(&graph, place_of(&graph, v), NEW_TASK);
    assert_eq!(asked_of(&graph, SEQUENCE, at(&graph, v), Joined::Fresh(beside)), "allowed");
    assert_eq!(asked_of(&graph, SEQUENCE, at(&graph, v), Joined::Fresh(Fresh { scope: None, ..beside })), "crosses_subprocess");
}

#[test]
fn an_event_on_the_edge_of_a_sub_process_has_one_side_outside_and_one_inside() {
    let (mut page, [x, v, t]) = sub_process();
    let [start, middle, end] = [("start-event", "left"), ("intermediate-event", "top"), ("end-event", "right")].map(|(master, edge)| {
        let event = page.put(master, 5.0, 5.0);
        page.put_on_edge(event, x, edge);
        event
    });
    // A sub-process inside the first: what stands in it is inside both.
    let inner = page.put("expanded-sub-process", 5.0, 5.0);
    let deep = page.put("task", 5.0, 5.0);
    page.put_in(inner, x);
    page.put_in(deep, inner);
    let graph = page.graph();
    for (from, to, answer) in [
        (t, start, "allowed"),
        (start, v, "allowed"),
        (v, start, "into_start"),
        (deep, start, "into_start"),
        (start, t, "crosses_subprocess"),
        (v, end, "allowed"),
        (end, t, "allowed"),
        (end, v, "out_of_end"),
        (end, deep, "out_of_end"),
        (t, end, "crosses_subprocess"),
        (middle, t, "allowed"),
        (middle, v, "crosses_subprocess"),
        (v, middle, "into_attached_event"),
    ] {
        assert_eq!(asked(&graph, SEQUENCE, from, to), answer, "from {from} to {to}, of {start} {middle} {end} {v} {deep} {t}");
    }
    // From which side the flow comes is not known while its other end is loose.
    assert_eq!(asked_of(&graph, SEQUENCE, Joined::Loose, at(&graph, start)), "allowed");
    assert_eq!(asked_of(&graph, SEQUENCE, at(&graph, end), Joined::Loose), "allowed");
}

#[test]
fn an_event_attached_to_a_task_takes_no_flow_and_a_compensation_event_gives_an_association_alone() {
    let mut page = Page::new();
    let [task, other] = [2.0, 5.0].map(|x| page.put("task", x, 5.0));
    let undo = page.put_with("task", 8.0, 5.0, &[("BpmnIsForCompensation", json!(true))]);
    let [timer, compensates] =
        ["Timer", "Compensation"].map(|trigger| page.put_with("intermediate-event", 2.0, 4.0, &[("BpmnTriggerOrResult", json!(trigger))]));
    let graph = page.graph_after(|doc| {
        attach(doc, timer, task);
        attach(doc, compensates, task);
    });
    assert_eq!([asked(&graph, SEQUENCE, other, timer), asked(&graph, SEQUENCE, timer, other)], ["into_attached_event", "allowed"]);
    assert_eq!(asked(&graph, SEQUENCE, compensates, other), "out_of_attached_compensation");
    assert_eq!([asked(&graph, SEQUENCE, other, undo), asked(&graph, SEQUENCE, undo, other)], ["compensation_activity"; 2]);
    let choose = |from: u32, to: u32| chosen(&graph, at(&graph, from), at(&graph, to));
    assert_eq!(choose(compensates, undo), Ok(FlowKind::Association(Direction::One)));
    assert_eq!(choose(compensates, other), Err("out_of_attached_compensation"), "the other task is not for compensation");
    assert_eq!(choose(timer, undo), Err("compensation_activity"), "the event does not compensate");
}

#[test]
fn an_event_sub_process_has_no_sequence_flow() {
    for master in ["expanded-sub-process", "sub-process"] {
        let mut page = Page::new();
        let task = page.put("task", 1.0, 1.0);
        let by_event = page.put_with(master, 5.0, 5.0, &[("BpmnBoundaryType", json!("Event"))]);
        let graph = page.graph();
        assert_eq!([asked(&graph, SEQUENCE, task, by_event), asked(&graph, SEQUENCE, by_event, task)], ["event_subprocess"; 2], "{master}");
    }
}

#[test]
fn nothing_leads_into_a_shape_that_starts_the_process() {
    type Case<'a> = (&'a str, &'a [(&'a str, serde_json::Value)], &'a str);
    let mut page = Page::new();
    let task = page.put("task", 1.0, 1.0);
    let cases: [Case<'_>; 6] = [
        ("task", &[("BpmnTaskType", json!("Instantiating Receive"))], "into_instantiating"),
        ("task", &[("BpmnTaskType", json!("Receive")), ("BpmnInstantiate", json!(true))], "into_instantiating"),
        ("task", &[("BpmnTaskType", json!("Receive"))], "allowed"),
        // The row says nothing of another task.
        ("task", &[("BpmnTaskType", json!("User")), ("BpmnInstantiate", json!(true))], "allowed"),
        ("gateway", &[("BpmnGatewayType", json!("Exclusive Event (Instantiate)"))], "into_instantiating"),
        ("gateway", &[("BpmnGatewayType", json!("Parallel Event (Instantiate)"))], "into_instantiating"),
    ];
    for (master, rows, answer) in cases {
        let shape = page.put_with(master, 5.0, 5.0, rows);
        assert_eq!(asked(&page.graph(), SEQUENCE, task, shape), answer, "{master} {rows:?}");
    }
}

#[test]
fn an_event_based_gateway_leads_to_events_that_wait_or_to_receive_tasks() {
    let mut page = Page::new();
    let gateway = page.put_with("gateway", 1.0, 5.0, &[("BpmnExclusiveType", json!("Event"))]);
    let [receives, user, plain] = ["Receive", "User", "None"].map(|word| page.put_with("task", 4.0, 5.0, &[("BpmnTaskType", json!(word))]));
    let event = |page: &mut Page, trigger: &str| page.put_with("intermediate-event", 4.0, 5.0, &[("BpmnTriggerOrResult", json!(trigger))]);
    let [message, timer, error, none] = ["Message", "Timer", "Error", "None"].map(|trigger| event(&mut page, trigger));
    let throws = [("BpmnEventType", json!("Intermediate (Throwing)")), ("BpmnTriggerOrResult", json!("Message"))];
    let throwing = page.put_with("intermediate-event", 4.0, 5.0, &throws);
    let graph = page.graph();
    let from_gateway = |to: u32| asked(&graph, SEQUENCE, gateway, to);
    assert_eq!([receives, message, timer].map(from_gateway), ["allowed"; 3]);
    assert_eq!([user, plain, error, none, throwing, gateway].map(from_gateway), ["event_gateway_target"; 6]);
    // A new shape has no kind yet, and a person sets it next.
    let source = place_of(&graph, gateway);
    let end = ElementKind::Event { position: Position::End, trigger: Trigger::None };
    let new = [NEW_EVENT, NEW_TASK, end, graph.elements[source].kind].map(|kind| Joined::Fresh(Fresh::beside(&graph, source, kind)));
    let answers = new.map(|to| chosen(&graph, at(&graph, gateway), to));
    assert_eq!(answers, [Ok(SEQUENCE), Ok(SEQUENCE), Err("event_gateway_target"), Err("event_gateway_target")]);
    // Once it leads to the one, it does not lead to the other.
    let flow = page.join("sequence-flow", gateway, receives);
    let graph = page.graph();
    assert_eq!([message, timer, receives].map(|to| asked(&graph, SEQUENCE, gateway, to)), ["event_gateway_mix", "allowed", "allowed"]);
    // The end of that very flow may go from the task to the event.
    assert_eq!(may_join(&graph, SEQUENCE, at(&graph, gateway), at(&graph, message), Some(flow)), Ok(()));
}

#[test]
fn a_link_event_has_a_flow_in_or_a_flow_out() {
    let mut page = Page::new();
    let [task, other] = [1.0, 7.0].map(|x| page.put("task", x, 5.0));
    let link = page.put_with("intermediate-event", 4.0, 5.0, &[("BpmnTriggerOrResult", json!("Link"))]);
    assert_eq!(asked(&page.graph(), SEQUENCE, task, link), "into_catching_link");
    for (row, word) in [("BpmnEventType", "Intermediate (Throwing)"), ("BpmnTriggerOrResult", "Link")] {
        page.say(link, row, word);
    }
    let graph = page.graph();
    assert_eq!([asked(&graph, SEQUENCE, task, link), asked(&graph, SEQUENCE, link, other)], ["allowed"; 2]);
    assert_eq!(asked(&graph, SEQUENCE, link, link), "link_both_ways", "a flow to itself is both");
    let flow = page.join("sequence-flow", task, link);
    let graph = page.graph();
    assert_eq!([asked(&graph, SEQUENCE, link, other), asked(&graph, SEQUENCE, other, link)], ["link_both_ways", "allowed"]);
    assert_eq!(asked_of(&graph, SEQUENCE, at(&graph, link), Joined::Loose), "link_both_ways", "its other flow is known");
    // The flow that is turned round is not one more.
    assert_eq!(may_join(&graph, SEQUENCE, at(&graph, link), at(&graph, task), Some(flow)), Ok(()));
    // An association is no sequence flow.
    let mut page = Page::new();
    let task = page.put("task", 1.0, 5.0);
    let link = page.put_with("intermediate-event", 4.0, 5.0, &[("BpmnTriggerOrResult", json!("Link"))]);
    page.join("association", task, link);
    assert_eq!(asked(&page.graph(), SEQUENCE, link, task), "allowed");
}

#[test]
fn a_message_flow_joins_pools_activities_and_events_with_a_message() {
    let (mut page, [[first, _], [second, lane]], [t, u, v]) = two_pools();
    let mut put = |master: &str, rows: &[(&str, serde_json::Value)]| {
        let shape = page.put_with(master, 5.0, 3.0, rows);
        page.put_in(shape, lane);
        shape
    };
    let message = || ("BpmnTriggerOrResult", json!("Message"));
    let (start, start_with_message) = (put("start-event", &[]), put("start-event", &[message()]));
    let (end, end_with_message) = (put("end-event", &[]), put("end-event", &[message()]));
    let (catching, gateway) = (put("intermediate-event", &[message()]), put("gateway", &[]));
    let throwing = put("intermediate-event", &[("BpmnEventType", json!("Intermediate (Throwing)")), message()]);
    let graph = page.graph();
    for (to, answer) in [
        (u, "same_pool"),
        (first, "same_pool"),
        (second, "allowed"),
        (v, "allowed"),
        (start, "event_without_message"),
        (start_with_message, "allowed"),
        (catching, "allowed"),
        (end, "message_into_end"),
        (gateway, "not_a_message_end"),
        (lane, "not_a_message_end"),
        (throwing, "message_direction"),
    ] {
        assert_eq!(asked(&graph, MESSAGE, t, to), answer, "to {to}");
    }
    for (from, answer) in [
        (start_with_message, "message_out_of_start"),
        (catching, "message_direction"),
        (end, "event_without_message"),
        (end_with_message, "allowed"),
        (throwing, "allowed"),
        (second, "allowed"),
    ] {
        assert_eq!(asked(&graph, MESSAGE, from, t), answer, "from {from}");
    }
    let words = |from: u32, to: u32| may_join(&graph, MESSAGE, at(&graph, from), at(&graph, to), None).unwrap_err().reason.words();
    assert_eq!(words(t, start), "Set the event's trigger to Message first, then draw the message flow.");
    assert_eq!(words(end, t), "Set the event's result to Message first, then draw the message flow.");
    // A person sets the trigger of a new event next.
    let new = Joined::Fresh(Fresh { kind: NEW_EVENT, pool: None, scope: None });
    assert_eq!(asked_of(&graph, MESSAGE, at(&graph, t), new), "allowed");
}

#[test]
fn an_association_joins_a_note_to_anything_and_data_to_a_step() {
    let mut page = Page::new();
    let [task, note, end] = [("task", 1.0), ("text-annotation", 2.5), ("end-event", 4.0)].map(|(master, x)| page.put(master, x, 8.0));
    let [data, more, group] = [("data-object", 1.0), ("data-store", 2.5), ("group", 6.0)].map(|(master, x)| page.put(master, x, 3.0));
    let graph = page.graph();
    let choose = |from: u32, to: u32| chosen(&graph, at(&graph, from), at(&graph, to));
    let association = |direction: Direction| -> Result<FlowKind, &'static str> { Ok(FlowKind::Association(direction)) };
    assert_eq!([choose(task, note), choose(note, task), choose(note, group), choose(data, note)], [association(Direction::None); 4]);
    assert_eq!([choose(data, task), choose(task, more), choose(data, end)], [association(Direction::One); 3]);
    assert_eq!([choose(data, more), choose(group, task)], [Err("not_a_flow_object"); 2], "not of itself, though an association may be drawn");
    for (from, to) in [(end, group), (data, more)] {
        assert_eq!(may_join(&graph, FlowKind::Association(Direction::None), at(&graph, from), at(&graph, to), None), Ok(()));
    }
    // A loose end fits the first two kinds, and an association with a note or data at its other end.
    let to_nothing = |from: u32| chosen(&graph, at(&graph, from), Joined::Loose);
    assert_eq!([to_nothing(task), to_nothing(note), to_nothing(data)], [Ok(SEQUENCE), association(Direction::None), association(Direction::One)]);
    assert_eq!([to_nothing(end), to_nothing(group)], [Err("out_of_end"), Err("not_a_flow_object")]);
    assert_eq!(chosen(&graph, Joined::Loose, Joined::Loose), Ok(SEQUENCE));
    // A flow from a task to itself is for the check of the diagram.
    assert_eq!(asked(&graph, SEQUENCE, task, task), "allowed");
    // Nothing is asked of an end at a shape that is no element.
    assert_eq!(may_join(&graph, SEQUENCE, at(&graph, end), Joined::Plain, None), Ok(()));
}

#[test]
fn the_end_of_a_forbidden_flow_may_be_let_go_and_put_where_the_flow_is_allowed() {
    let (mut page, _, [t, u, v]) = two_pools();
    let flow = page.join("sequence-flow", t, u);
    let graph = page.graph_after(|doc| lead_to(doc, flow, v));
    let moved = |to: Joined| may_join(&graph, SEQUENCE, at(&graph, t), to, Some(flow)).map_err(|refusal| refusal.reason);
    assert_eq!([moved(at(&graph, v)), moved(Joined::Loose), moved(at(&graph, u))], [Err(Reason::CrossesPool), Ok(()), Ok(())]);
}

#[test]
fn a_word_that_is_no_kind_is_refused_for_no_kind_and_the_other_rules_hold() {
    let mut page = Page::new();
    let (task, gateway) = (page.put("task", 1.0, 5.0), page.put_with("gateway", 1.0, 7.0, &[("BpmnExclusiveType", json!("Event"))]));
    let masters = [("intermediate-event", 3.0), ("end-event", 5.0), ("task", 7.0)];
    let [odd_type, odd_result, odd_task] = masters.map(|(master, x)| page.put(master, x, 5.0));
    let two_figures = page.put("task", 9.0, 5.0);
    let graph = page.graph_after(|doc| {
        write(doc, odd_type, "BpmnEventType", "Orbit");
        write(doc, odd_result, "BpmnTriggerOrResult", "Orbit");
        write(doc, odd_task, "BpmnTaskType", "Orbit");
        write(doc, two_figures, "BpmnElementType", "Gateway");
    });
    assert_eq!(asked(&graph, SEQUENCE, task, odd_type), "allowed", "an unknown type is not Start, the first of its list");
    assert_eq!([asked(&graph, SEQUENCE, gateway, odd_task), asked(&graph, SEQUENCE, gateway, two_figures)], ["allowed"; 2]);
    assert_eq!(asked(&graph, SEQUENCE, odd_result, task), "out_of_end", "its type is known");
    assert_eq!(asked(&graph, SEQUENCE, gateway, odd_result), "event_gateway_target");
    assert_eq!(asked(&graph, MESSAGE, odd_result, task), "same_pool", "an unknown result is not None");
    assert_eq!(asked(&graph, MESSAGE, odd_type, task), "event_without_message", "its trigger is known");
}

#[test]
fn a_place_that_is_not_in_the_graph_is_asked_nothing() {
    let graph = ProcessGraph::default();
    for kind in [SEQUENCE, MESSAGE] {
        assert_eq!(may_join(&graph, kind, Joined::Element(7), Joined::Element(8), Some(9)), Ok(()));
    }
}

#[test]
fn an_end_at_a_part_of_an_element_is_at_the_element() {
    let mut page = Page::new();
    let task = page.put("task", 3.0, 5.0);
    let plain = page.run("shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 5.0}))["id"].as_u64().unwrap();
    let plain = u32::try_from(plain).unwrap();
    let (graph, doc) = (page.graph(), page.s.document().unwrap());
    let shape = |id: u32| doc.shape(&doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap()).unwrap();
    let part = shape(task).children.get(0).map(|member| member.id).unwrap();
    let joined = |id: u32| Joined::of_shape(&graph, doc, 1, id).ok();
    let whole = Some(at(&graph, task));
    assert_eq!([joined(task), joined(part), joined(plain), joined(9_999)], [whole, whole, Some(Joined::Plain), None]);
}

#[test]
fn the_page_is_read_once_for_a_question() {
    let mut page = Page::new();
    let [data, task] = [("data-object", 1.0), ("task", 4.0)].map(|(master, x)| page.put(master, x, 5.0));
    page.join("association", data, task);
    let rows = page.s.document().unwrap().page(1).unwrap().connects.len();
    assert_eq!(rows, 2);
    crate::tally::draw::reset();
    // The first two kinds are asked about in vain.
    let answer = page.run("bpmn.may_join", json!({"from": data, "to": task}));
    assert_eq!((&answer["flow"], crate::tally::draw::connect_rows_read()), (&json!("association"), rows));
}

#[test]
fn a_flow_has_a_word_for_a_program_and_the_word_of_its_row() {
    for (kind, word, row) in [
        (SEQUENCE, "sequence", "Sequence Flow"),
        (MESSAGE, "message", "Message Flow"),
        (FlowKind::Association(Direction::One), "association", "Association"),
    ] {
        assert_eq!((kind.word(), kind.row_word()), (word, row));
    }
}
