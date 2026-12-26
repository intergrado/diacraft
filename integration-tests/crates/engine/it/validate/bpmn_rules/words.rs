//! Each word the BPMN rules are written with, alone on a small page (section B).

use diacraft_engine::validate::rule_sets::bpmn::words::{
    Flow, Gateway, activity, all, attached, attached_to_expanded, begin_shapes, both_ends, boundary, catching, conditional, conditional_out,
    connected_in, connected_out, count, depth, either, end, end_shapes, expanded, filtered, flow, flows, flows_in, flows_out, gateway, glued_by,
    glued_to, has_source_and_target, in_pool, intermediate_non_interrupting, is_a, members, none, on_edge_of, on_its_page, on_page, other_trigger,
    parents, row_is, row_is_other, row_on, some, start, start_interrupting, start_non_interrupting, task, throwing, trigger, used_in_scope,
    where_it_holds,
};
use serde_json::json;

use super::bench::{ASSOCIATION, Bench, MESSAGE, SEQUENCE};

/// The types of event, as their Shape Data row holds them.
const EVENTS: [&str; 6] = ["Start", "Start (Non-Interrupting)", "Intermediate", "Intermediate (Non-Interrupting)", "Intermediate (Throwing)", "End"];

/// A condition that is false.
const NO: &str = "1=2";

/// Expanded sub-processes one inside the other, the outermost first.
pub(super) fn nested(b: &mut Bench, levels: usize) -> Vec<u32> {
    let mut made: Vec<u32> = Vec::new();
    for size in [(10.4, 7.6), (8.6, 6.4), (6.9, 5.0), (4.4, 3.0)].into_iter().take(levels) {
        let inside = made.last().copied();
        made.push(b.sub_process((5.5, 4.4), size, inside));
    }
    made
}

// ---- what expressions are made of -------------------------------------------------------------------------------------------------------

#[test]
fn conditions_and_sets_are_put_together() {
    let mut b = Bench::new();
    let (t, g) = (b.task((2.0, 6.0)), b.gateway((5.0, 6.0)));
    let (is_task, is_gateway) = (is_a("Task"), is_a("Gateway"));
    assert!(b.is(t, &either(&[is_task.clone(), is_gateway.clone()])) && !b.is(t, &all(&[is_task.clone(), is_gateway.clone()])));
    assert!(b.is(t, &all(&[is_task.clone(), either(&[is_gateway.clone(), is_task.clone()])])));
    let tasks = filtered("ThePage!SHAPESONPAGE()", &is_task);
    assert_eq!((b.found(g, &tasks), b.number(g, &count(&tasks))), (vec![t], 1.0));
    assert!(b.is(g, &some(&tasks)) && !b.is(g, &none(&tasks)));
    let nothing = filtered("ThePage!SHAPESONPAGE()", NO);
    assert!(b.is(g, &none(&nothing)) && !b.is(g, &some(&nothing)));
}

#[test]
fn what_stands_behind_a_condition_is_worked_out_only_where_the_condition_holds() {
    let mut b = Bench::new();
    let (t, g) = (b.task((2.0, 6.0)), b.gateway((5.0, 6.0)));
    // A function that DiaCraft does not have says nothing where it is worked out.
    let unknown = where_it_holds(&is_a("Gateway"), "NOSUCHFUNCTION()");
    assert_eq!((b.answers(t, &unknown), b.answers(g, &unknown)), (Some(false), None));
    let marked = where_it_holds(&is_a("Gateway"), &row_on("BpmnMarkerVisible"));
    assert_eq!(b.answers(g, &marked), Some(false));
    b.set(g, "BpmnMarkerVisible", "true");
    assert_eq!(b.answers(g, &marked), Some(true));
}

/// A row that the shape lacks makes the whole condition not true, wherever it stands in it.
#[test]
fn a_condition_that_names_a_row_the_shape_lacks_is_not_true_whatever_stands_before_the_row() {
    let mut b = Bench::new();
    let (t, g) = (b.task((2.0, 6.0)), b.gateway((5.0, 6.0)));
    let marked = row_is("BpmnMarkerVisible", "false");
    for condition in [either(&[is_a("Task"), marked.clone()]), format!("IF({},TRUE,{marked})", is_a("Task")), format!("NOT({marked})")] {
        assert_eq!(b.answers(t, &condition), None, "{condition}");
        assert!(!b.is(t, &condition), "{condition}");
    }
    assert!(b.is(g, &either(&[is_a("Task"), marked.clone()])));
    // The condition of each of two sets is worked out for itself.
    let on_page = |condition: &str| some(&on_its_page(condition));
    assert!(!b.is(t, &row_is("BpmnMarkerVisible", "false")) && b.is(t, &either(&[on_page(&is_a("Task")), on_page(&marked)])));
}

#[test]
fn the_shapes_of_the_page_are_found_from_the_page_and_from_a_shape() {
    let mut b = Bench::new();
    let (s, t) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)));
    let x = b.sub_process((5.0, 2.5), (6.0, 3.0), None);
    let inside = b.start((5.0, 2.5));
    assert_eq!((b.found_on_page(&on_page(&start())), b.found(t, &on_its_page(&start()))), (vec![s, inside], vec![s, inside]));
    assert_eq!((b.found_on_page(&on_page(&expanded())), b.found(t, &on_its_page(&expanded()))), (vec![x], vec![x]));
    assert_eq!(b.found(t, &on_page(&start())), Vec::<u32>::new(), "a shape that names no page finds none");
}

// ---- category and kind ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_is_of_a_category_that_its_own_list_holds() {
    let mut b = Bench::new();
    let (t, c, g) = (b.task((1.5, 7.5)), b.collapsed((3.5, 7.5)), b.gateway((5.5, 7.5)));
    let x = b.sub_process((5.5, 4.0), (6.0, 3.0), None);
    let of = |category: &str| [t, c, g, x].map(|id| b.is(id, &is_a(category)));
    assert_eq!(of("Task"), [true, false, false, false]);
    assert_eq!(of("Collapsed Sub-Process"), [false, true, false, false]);
    assert_eq!(of("Gateway"), [false, false, true, false]);
    assert_eq!([t, c, g, x].map(|id| b.is(id, &expanded())), [false, false, false, true]);
    assert_eq!([t, c, g, x].map(|id| b.is(id, &activity())), [true, true, false, true]);
}

#[test]
fn a_kind_is_read_from_its_shape_data_row_in_any_letter_case_and_never_from_a_tick() {
    let mut b = Bench::new();
    let (s, t) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)));
    assert!(b.is(s, &row_is("BpmnEventType", "start")) && !b.is(s, &row_is("BpmnEventType", "End")));
    b.run("sheet.set_cell", json!({"id": s, "cell": "Prop.BpmnEventType", "formula": "\"eNd\""}));
    assert!(b.is(s, &end()) && !b.is(s, &start()), "the row holds another case");
    b.run("sheet.set_cell", json!({"id": s, "cell": "Actions.Start.Checked", "formula": "1"}));
    b.run("sheet.set_cell", json!({"id": s, "cell": "Actions.End.Checked", "formula": "0"}));
    assert!(b.is(s, &end()) && !b.is(s, &start()), "the tick is of another kind");
    assert!(!b.is(t, &row_is("BpmnEventType", "Start")), "a row the shape lacks holds no word");
}

#[test]
fn a_row_holds_another_word_only_where_the_shape_has_the_row() {
    let mut b = Bench::new();
    let (e, t) = (b.event("Start", "Message", (2.0, 6.0)), b.task((5.0, 6.0)));
    assert!(b.is(e, &row_is_other("BpmnTriggerOrResult", &["None", "Timer"])) && b.is(e, &other_trigger(&["None", "Timer"])));
    assert!(!b.is(e, &row_is_other("BpmnTriggerOrResult", &["Timer", "MESSAGE"])) && !b.is(e, &other_trigger(&["Message"])));
    assert!(!b.is(t, &other_trigger(&["None", "Timer"])), "a task has no trigger");
}

#[test]
fn a_row_that_says_yes_or_no_is_read_as_it_stands() {
    let mut b = Bench::new();
    let (yes, no, e) = (b.task((2.0, 6.0)), b.task((5.0, 6.0)), b.end((8.0, 6.0)));
    b.set(yes, "BpmnIsForCompensation", "true");
    let (on, off) = (row_on("BpmnIsForCompensation"), format!("NOT({})", row_on("BpmnIsForCompensation")));
    assert_eq!([yes, no, e].map(|id| b.answers(id, &on)), [Some(true), Some(false), None]);
    assert_eq!([yes, no, e].map(|id| b.answers(id, &off)), [Some(false), Some(true), None], "an event has no such row");
}

#[test]
fn each_type_of_event_has_its_word_and_a_start_event_is_of_two() {
    let mut b = Bench::new();
    let made: Vec<u32> = EVENTS.iter().zip([1.5, 3.0, 4.5, 6.0, 7.5, 9.0]).map(|(kind, x)| b.event(kind, "Message", (x, 6.0))).collect();
    let word = |condition: String| made.iter().map(|id| b.is(*id, &condition)).collect::<Vec<_>>();
    let only = |at: usize| (0..EVENTS.len()).map(|n| n == at).collect::<Vec<_>>();
    assert_eq!(word(start()), [true, true, false, false, false, false]);
    let words = [start_interrupting(), start_non_interrupting(), catching(), intermediate_non_interrupting(), throwing(), end()];
    for (at, condition) in words.into_iter().enumerate() {
        assert_eq!(word(condition), only(at), "{}", EVENTS[at]);
    }
}

#[test]
fn a_trigger_is_the_one_of_the_event_whatever_its_type() {
    let mut b = Bench::new();
    let (i, e) = (b.event("Intermediate", "Timer", (2.0, 6.0)), b.event("End", "Terminate", (5.0, 6.0)));
    let plain = b.start((8.0, 6.0));
    assert!(b.is(i, &trigger("Timer")) && b.is(e, &trigger("Terminate")) && b.is(plain, &trigger("None")));
    assert!(!b.is(i, &trigger("None")) && !b.is(e, &trigger("Timer")));
}

#[test]
fn each_type_of_gateway_has_its_word_and_an_event_based_one_is_of_three() {
    let kinds: [(Gateway, &[(&str, &str)]); 8] = [
        (Gateway::ExclusiveData, &[]),
        (Gateway::ExclusiveDataWithMarker, &[("BpmnMarkerVisible", "true")]),
        (Gateway::ExclusiveEvent, &[("BpmnExclusiveType", "Event")]),
        (Gateway::ExclusiveInstantiate, &[("BpmnGatewayType", "Exclusive Event (Instantiate)")]),
        (Gateway::ParallelInstantiate, &[("BpmnGatewayType", "Parallel Event (Instantiate)")]),
        (Gateway::Inclusive, &[("BpmnGatewayType", "Inclusive")]),
        (Gateway::Parallel, &[("BpmnGatewayType", "Parallel")]),
        (Gateway::Complex, &[("BpmnGatewayType", "Complex")]),
    ];
    let mut b = Bench::new();
    let mut made = Vec::new();
    for (n, (_, rows)) in (0_u32..).zip(&kinds) {
        let id = b.gateway((1.2 + 1.2 * f64::from(n), 6.0));
        rows.iter().for_each(|(row, value)| b.set(id, row, value));
        made.push(id);
    }
    for (at, (kind, _)) in kinds.iter().enumerate() {
        let said: Vec<bool> = made.iter().map(|id| b.is(*id, &gateway(*kind))).collect();
        assert_eq!(said, (0..kinds.len()).map(|n| n == at).collect::<Vec<_>>(), "{kind:?}");
    }
    let by_events: Vec<bool> = made.iter().map(|id| b.is(*id, &gateway(Gateway::EventBased))).collect();
    assert_eq!(by_events, [false, false, true, true, true, false, false, false]);
}

#[test]
fn a_sub_process_that_keeps_the_word_of_a_task_type_is_no_task_of_it() {
    let mut b = Bench::new();
    let (receive, was) = (b.task((2.0, 6.0)), b.task((5.0, 6.0)));
    b.set(receive, "BpmnTaskType", "Receive");
    b.set(was, "BpmnTaskType", "Receive");
    b.set(was, "BpmnActivityType", "Sub-Process");
    assert!(b.is(receive, &task("Receive")) && !b.is(receive, &task("Send")));
    assert!(b.is(was, &row_is("BpmnTaskType", "Receive")) && !b.is(was, &task("Receive")));
}

#[test]
fn an_activity_has_the_boundary_that_its_row_says() {
    let mut b = Bench::new();
    let x = b.sub_process((5.5, 4.0), (6.0, 3.0), None);
    assert!(b.is(x, &boundary("Default")) && !b.is(x, &boundary("Event")));
    b.set(x, "BpmnBoundaryType", "Event");
    assert!(b.is(x, &boundary("Event")));
}

#[test]
fn each_kind_of_flow_has_its_word_and_a_sequence_flow_may_be_conditional() {
    let mut b = Bench::new();
    let (one, two) = (b.task((2.0, 6.0)), b.task((7.0, 6.0)));
    let made = [SEQUENCE, MESSAGE, ASSOCIATION].map(|kind| b.flow(kind, one, two));
    let (asked, default) = (b.flow(SEQUENCE, one, two), b.flow(SEQUENCE, one, two));
    b.set(asked, "BpmnConditionType", "Expression");
    b.set(default, "BpmnConditionType", "Default");
    for (at, kind) in [Flow::Sequence, Flow::Message, Flow::Association].into_iter().enumerate() {
        assert_eq!(made.map(|id| b.is(id, &flow(kind))), [0, 1, 2].map(|n| n == at), "{kind:?}");
    }
    assert!(!b.is(one, &flow(Flow::Sequence)), "a task is no flow");
    assert_eq!([made[0], asked, default].map(|id| b.is(id, &conditional())), [false, true, false]);
}

// ---- what is glued ----------------------------------------------------------------------------------------------------------------------

#[test]
fn flows_are_told_apart_by_direction_and_by_kind() {
    let mut b = Bench::new();
    let (before, t, after) = (b.task((2.0, 6.0)), b.task((5.0, 6.0)), b.task((8.0, 6.0)));
    let (into, out) = (b.flow(SEQUENCE, before, t), b.flow(SEQUENCE, t, after));
    let (message, link) = (b.flow(MESSAGE, after, t), b.flow(ASSOCIATION, t, before));
    assert_eq!((b.found(t, &flows_in(Flow::Sequence)), b.found(t, &flows_out(Flow::Sequence))), (vec![into], vec![out]));
    assert_eq!((b.found(t, &flows_in(Flow::Message)), b.found(t, &flows_out(Flow::Message))), (vec![message], vec![]));
    assert_eq!((b.found(t, &flows(Flow::Sequence)), b.found(t, &flows(Flow::Association))), (vec![into, out], vec![link]));
    let loose = b.flow(SEQUENCE, after, (9.5, 3.0));
    assert_eq!(b.found(after, &flows_out(Flow::Sequence)), [loose], "its far end is loose");
    let round = b.flow(SEQUENCE, before, before);
    assert_eq!(b.found(before, &flows(Flow::Sequence)), [into, round], "a flow glued by both its ends counts once");
}

#[test]
fn only_a_conditional_sequence_flow_going_out_is_one() {
    let mut b = Bench::new();
    let (t, other) = (b.task((2.0, 6.0)), b.task((7.0, 6.0)));
    let made = ["None", "Expression", "Default"].map(|condition| {
        let id = b.flow(SEQUENCE, t, other);
        b.set(id, "BpmnConditionType", condition);
        id
    });
    assert_eq!((b.found(t, &conditional_out()), b.found(other, &conditional_out())), (vec![made[1]], vec![]));
}

#[test]
fn a_flow_has_a_source_and_a_target_when_one_shape_is_at_each_end() {
    let mut b = Bench::new();
    let (one, two) = (b.task((2.0, 6.0)), b.task((7.0, 6.0)));
    let (whole, round, loose) = (b.flow(SEQUENCE, one, two), b.flow(SEQUENCE, one, one), b.flow(SEQUENCE, one, (4.0, 3.0)));
    assert_eq!(
        (b.found(whole, &begin_shapes()), b.found(whole, &end_shapes()), b.found(whole, &both_ends())),
        (vec![one], vec![two], vec![one, two])
    );
    assert_eq!(b.found(round, &both_ends()), [one], "one shape at both ends counts once");
    assert_eq!((b.found(loose, &begin_shapes()), b.found(loose, &end_shapes())), (vec![one], vec![]));
    assert_eq!([whole, round, loose].map(|id| b.is(id, &has_source_and_target())), [true, true, false]);
}

#[test]
fn a_flow_with_a_loose_end_connects_no_shape() {
    let mut b = Bench::new();
    let (s, t) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)));
    b.flow(SEQUENCE, s, t);
    b.flow(SEQUENCE, t, (8.0, 3.0));
    assert_eq!((b.found(t, &connected_in()), b.found(t, &connected_out())), (vec![s], vec![]));
    assert_eq!((b.found(s, &connected_in()), b.found(s, &connected_out())), (vec![], vec![t]));
}

#[test]
fn a_shape_glued_to_another_with_no_flow_between_is_seen_from_both() {
    let mut b = Bench::new();
    let (t, i) = (b.task((4.0, 6.0)), b.event("Intermediate", "Error", (4.0, 5.6)));
    b.attach(i, t);
    assert_eq!((b.found(i, &glued_to()), b.found(i, &glued_by())), (vec![t], vec![]));
    assert_eq!((b.found(t, &glued_to()), b.found(t, &glued_by())), (vec![], vec![i]));
}

// ---- containers -------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_is_on_the_edge_of_a_container_that_the_condition_is_true_of() {
    let mut b = Bench::new();
    let x = b.sub_process((5.5, 4.0), (6.0, 3.0), None);
    let (on, inside) = (b.event("Intermediate", "Timer", (4.0, 2.5)), b.event("Intermediate", "Timer", (6.0, 4.0)));
    b.on_edge(on, x, "bottom");
    assert_eq!((b.found(on, &on_edge_of(&expanded())), b.found(inside, &on_edge_of(&expanded()))), (vec![x], vec![]));
    assert_eq!(b.found(on, &on_edge_of(&row_on("BpmnIsATransaction"))), Vec::<u32>::new());
    b.set(x, "BpmnIsATransaction", "true");
    assert_eq!(b.found(on, &on_edge_of(&row_on("BpmnIsATransaction"))), [x]);
}

#[test]
fn an_event_is_attached_in_two_meanings() {
    let mut b = Bench::new();
    let (t, c) = (b.task((1.5, 7.5)), b.collapsed((3.5, 7.5)));
    let x = b.sub_process((5.5, 3.5), (6.0, 3.0), None);
    let mut event = |at| b.event("Intermediate", "Error", at);
    let (on_task, on_collapsed) = (event((1.5, 7.1)), event((3.5, 7.1)));
    let (on_edge, glued, free) = (event((4.0, 2.0)), event((9.5, 3.5)), event((9.5, 7.5)));
    b.attach(on_task, t);
    b.attach(on_collapsed, c);
    b.on_edge(on_edge, x, "bottom");
    b.attach(glued, x);
    let events = [on_task, on_collapsed, on_edge, glued, free];
    assert_eq!(events.map(|id| b.is(id, &attached())), [true, true, true, false, false]);
    assert_eq!(events.map(|id| b.is(id, &attached_to_expanded())), [false, false, true, true, false]);
}

#[test]
fn a_shape_in_a_lane_is_in_a_pool_and_the_lane_and_the_frame_are_its_parents() {
    let mut b = Bench::new();
    let pool = b.pool((5.5, 6.0));
    let (inside, outside) = (b.task((5.5, 6.0)), b.task((9.5, 2.0)));
    assert_eq!(b.found(inside, &parents(&is_a("Swimlane"))), [pool.lane]);
    assert_eq!((b.found(inside, &parents(&is_a("CFF List"))), b.found(inside, &parents(&is_a("Pool")))), (vec![pool.list], vec![pool.frame]));
    assert_eq!(b.found(outside, &parents("TRUE")), Vec::<u32>::new());
    assert!(b.is(inside, &in_pool()) && !b.is(outside, &in_pool()));
    let x = b.sub_process((3.0, 2.5), (5.0, 3.0), None);
    let in_x = b.task((3.0, 3.2));
    assert_eq!((b.found(in_x, &parents(&expanded())), b.is(in_x, &in_pool())), (vec![x], false), "a sub-process is no pool");
}

#[test]
fn depth_counts_the_expanded_sub_processes_round_a_shape_and_members_are_nested_ones_too() {
    let mut b = Bench::new();
    let top = b.end((0.6, 0.3));
    let boxes = nested(&mut b, 3);
    let (first, third) = (b.task((1.0, 7.6)), b.task((5.5, 4.4)));
    assert_eq!([top, first, third].map(|id| b.number(id, &depth())), [0.0, 1.0, 3.0]);
    assert_eq!([0, 1, 2].map(|at| b.number(boxes[at], &depth())), [0.0, 1.0, 2.0], "a sub-process is not in itself");
    let edge = b.event("Intermediate", "Timer", (5.5, 6.9));
    b.on_edge(edge, boxes[2], "top");
    assert_eq!(b.number(edge, &depth()), 3.0, "on an edge is inside");
    assert_eq!([0, 1, 2].map(|at| b.found(boxes[at], &members(&is_a("Task")))), [vec![first, third], vec![third], vec![third]]);
    assert_eq!(b.found(boxes[0], &members(&expanded())), [boxes[1], boxes[2]]);
}

/// At the page's top level: a start or an end event there counts, whichever, and one inside a sub-process does not.
#[test]
fn at_the_top_level_an_event_of_the_top_level_is_used() {
    for start_event in [true, false] {
        let mut b = Bench::new();
        let t = b.task((1.5, 7.5));
        b.sub_process((5.5, 3.0), (6.0, 3.0), None);
        b.start((5.5, 3.0));
        b.event("Intermediate", "None", (5.0, 7.5));
        assert!(!b.is(t, &used_in_scope()), "the only start event is inside a sub-process");
        if start_event {
            b.start((3.5, 7.5))
        } else {
            b.end((3.5, 7.5))
        };
        assert!(b.is(t, &used_in_scope()), "a start event: {start_event}");
    }
}

/// One level deep: an event directly in the sub-process, or on its edge.
#[test]
fn inside_a_sub_process_an_event_of_that_sub_process_is_used() {
    let mut b = Bench::new();
    b.start((1.0, 8.0));
    let x = b.sub_process((5.5, 4.0), (6.0, 3.0), None);
    let t = b.task((4.5, 4.0));
    assert_eq!((b.number(t, &depth()), b.is(t, &used_in_scope())), (1.0, false), "the only start event is outside");
    let s = b.start((6.5, 4.0));
    assert!(b.is(t, &used_in_scope()));
    b.on_edge(s, x, "left");
    assert!(b.is(t, &used_in_scope()), "on the edge");
}

/// Two levels deep: an event as deep as the shape counts in a sibling sub-process too, and one a level higher does not.
#[test]
fn two_deep_an_event_of_a_sibling_sub_process_is_used_and_one_a_level_higher_is_not() {
    let mut b = Bench::new();
    let outer = b.sub_process((5.5, 4.4), (10.4, 7.6), None);
    let (left, right) = (b.sub_process((3.2, 4.4), (4.2, 3.0), Some(outer)), b.sub_process((7.8, 4.4), (4.2, 3.0), Some(outer)));
    let t = b.task((3.2, 4.4));
    b.end((5.5, 7.3));
    assert_eq!((b.found(t, &parents(&expanded())), b.is(t, &used_in_scope())), (vec![outer, left], false), "the event is one deep");
    let e = b.end((7.8, 4.4));
    assert_eq!(b.found(e, &parents(&expanded())), [outer, right]);
    assert!(b.is(t, &used_in_scope()));
}

/// Three deep an event counts, and four deep none does.
#[test]
fn three_deep_an_event_is_used_and_four_deep_none_is() {
    for (levels, used) in [(3_u32, true), (4, false)] {
        let mut b = Bench::new();
        nested(&mut b, usize::try_from(levels).unwrap());
        let t = b.task((4.7, 4.4));
        assert!(!b.is(t, &used_in_scope()), "{levels} deep with no event");
        b.start((6.4, 4.4));
        assert_eq!((b.number(t, &depth()), b.is(t, &used_in_scope())), (f64::from(levels), used));
    }
}
