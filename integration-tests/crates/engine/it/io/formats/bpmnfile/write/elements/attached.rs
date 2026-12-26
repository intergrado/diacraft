//! Events on the edge of an activity.

use diacraft_doc::RowKey;

use super::*;

/// The two formulas of the text handle of an event that is glued to the point 1 of the shape `#`.
const AT_THE_POINT: &str = "PAR(PNT(#!Connections.X1,#!Connections.Y1))";

/// Drops an intermediate event with the trigger `trigger`.
fn event(d: &mut Drawing, name: &str, trigger: &str) -> u32 {
    let id = d.drop(1, "intermediate-event", name);
    d.say(1, id, "BpmnTriggerOrResult", trigger);
    id
}

/// Attaches the event to the activity by hand as a drawing holds it, for no command does it yet: the text handle glued to a connection point, and with `has_formulas` its two
/// formulas.
fn attach(d: &mut Drawing, event: u32, activity: u32, has_formulas: bool) {
    d.by_hand(|doc| {
        glue(doc, 1, (event, "Controls.Row_1"), (activity, "Connections.X1"));
        for cell in ["X", "Y"].into_iter().filter(|_| has_formulas) {
            let addr = CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell);
            write_cell(doc, [1, event], &addr, &AT_THE_POINT.replace('#', &format!("Sheet.{activity}")));
        }
    });
}

fn on_edge(d: &mut Drawing, event: u32, container: u32, edge: &str) {
    run(&mut d.s, "container.attach_edge", json!({"page": 1, "id": event, "container": container, "edge": edge}));
}

#[test]
fn v6_an_event_is_attached_by_its_record_and_not_by_its_place() {
    let mut d = Drawing::new();
    let (_, desk) = d.pool(1, "Shop", 16.0);
    d.write(1, desk, "Desk");
    let task = d.drop_at(1, "task", "T", [5.0, 16.0]);
    run(&mut d.s, "container.add_member", json!({"page": 1, "ids": [task], "container": desk}));
    let late = event(&mut d, "Late", "Timer");
    attach(&mut d, late, task, true);
    let wide = d.drop_at(1, "expanded-sub-process", "X", [5.0, 5.0]);
    let beside = event(&mut d, "Beside", "Message");
    d.say(1, beside, "BpmnEventType", "Intermediate (Non-Interrupting)");
    on_edge(&mut d, beside, wide, "bottom");
    let lies = d.drop_at(1, "intermediate-event", "Lies", [5.0, 15.6]);
    d.say(1, lies, "BpmnTriggerOrResult", "Timer");
    let glued = event(&mut d, "Glued", "Timer");
    attach(&mut d, glued, task, false);

    let out = d.export();
    let id = |name: &str| out.node(name).attr("id").unwrap().to_owned();
    assert_eq!(kind(out.node("Late")), format!("boundaryEvent attachedToRef={} [timerEventDefinition]", id("T")));
    assert_eq!(kind(out.node("Beside")), format!("boundaryEvent attachedToRef={} cancelActivity=false [messageEventDefinition]", id("X")));
    assert_eq!(["Lies", "Glued"].map(|name| kind(out.node(name))), ["intermediateCatchEvent [timerEventDefinition]"; 2]);
    assert_eq!(out.all("boundaryEvent").len(), 2);
    let lane = &out.lane_sets(out.all("process").into_iter().find(|process| process.child("laneSet").is_some()).unwrap())[0].1[0];
    // The lane takes in what is dropped on it, and the task does not: the event that lies on the edge of the task is a step beside it.
    assert_eq!(lane, &("Desk".to_owned(), ["T", "Late", "Lies"].map(str::to_owned).to_vec()), "an attached event is in the lane of its activity");
    assert_eq!(out.processes()[0], "process Page-1 [subProcess X, boundaryEvent Beside, intermediateCatchEvent Glued]");
    assert_eq!(out.classes(), [""; 0]);

    // On the plane an attached event stands after its activity, so that it is drawn over it.
    let shapes: Vec<_> = out.root.child("BPMNDiagram").map(everything).unwrap().into_iter().filter_map(|el| el.attr("bpmnElement")).collect();
    let place = |name: &str| shapes.iter().position(|of| *of == id(name)).unwrap();
    assert!(place("T") < place("Late") && place("X") < place("Beside"), "{shapes:?}");
}

/// A start and an end event on the edge of a sub-process are inside it. A flow between one of them and something outside joins the sub-process and is drawn to the event,
/// and a flow inside joins the event.
#[test]
fn v7_a_start_and_an_end_event_on_the_edge_of_a_sub_process_are_inside_it() {
    let mut d = Drawing::new();
    let wide = d.drop_at(1, "expanded-sub-process", "X", [5.0, 5.0]);
    let start = d.drop(1, "start-event", "In");
    on_edge(&mut d, start, wide, "left");
    let task = d.put(1, wide, "task", "T");
    let end = d.drop(1, "end-event", "Out");
    on_edge(&mut d, end, wide, "right");
    let outside = d.drop(1, "task", "U");
    let flows = [("a", outside, start), ("b", start, task), ("through", start, end), ("last", end, outside)];
    let [a, b, through, last] = flows.map(|(text, from, to)| format!("flow_1_{}", d.flow(1, "sequence-flow", text, [from, to])));
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [subProcess X [startEvent In, task T, endEvent Out], task U]"]);
    assert_eq!(out.classes(), [""; 0]);

    let named = |id: &str| ends(out.with_id(id)).map(|end| name(out.with_id(&end)));
    assert_eq!([&a, &b, &through, &last].map(|id| named(id)), [["U", "X"], ["In", "T"], ["In", "Out"], ["X", "U"]]);
    assert_eq!([&a, &b, &through, &last].map(|id| name(out.holder(id))), ["Page-1", "X", "X", "Page-1"]);
    let drawn = |name: &str| out.drawn(name).attr("id");
    assert_eq!((out.edge(&a).attr("targetElement"), out.edge(&last).attr("sourceElement")), (drawn("In"), drawn("Out")));
    assert_eq!((out.edge(&b).attr("sourceElement"), out.edge(&b).attr("targetElement")), (None, None), "what the flow itself says is not said twice");
    let listed = |name: &str, way: &str| -> Vec<String> { out.node(name).children_named(way).map(|flow| flow.text().trim().to_owned()).collect() };
    assert!(listed("In", "incoming").is_empty() && listed("Out", "outgoing").is_empty(), "nothing leads into a start or out of an end");
    assert_eq!([listed("X", "incoming"), listed("X", "outgoing")], [vec![a], vec![last]]);

    let mut again = out.opened();
    let graph = run(&mut again.s, "bpmn.graph", json!({"page": 1}));
    for (text, from, to) in [("a", "U", "In"), ("b", "In", "T"), ("through", "In", "Out"), ("last", "Out", "U")] {
        let flow = graph["flows"].as_array().unwrap().iter().find(|flow| flow["name"] == text).unwrap();
        assert_eq!([&flow["from"], &flow["to"]], [from, to].map(|name| again.told(1, name)["shape"].clone()).each_ref(), "{text}");
    }
}

/// An event whose activity is hidden is one of the flow.
#[test]
fn e7_an_event_on_a_hidden_activity_is_an_intermediate_event() {
    let mut d = Drawing::new();
    let task = d.drop(1, "task", "T");
    let late = event(&mut d, "Late", "Timer");
    attach(&mut d, late, task, true);
    d.hide(1, &[task]);
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [intermediateCatchEvent Late]"]);
    out.assert_noted("bpmn_write_kind_changed", 1, &["Late: attached event, saved as an intermediate event"]);
    out.assert_noted("bpmn_write_hidden_left_out", 1, &["T"]);
}

/// The pool and the lane of an attached event are those of its activity, whatever its own ties say.
#[test]
fn e8_the_activity_decides_the_pool_of_an_attached_event() {
    let mut d = Drawing::new();
    let (shop, desk) = d.pool(1, "Shop", 16.0);
    let (_, till) = d.pool(1, "Bank", 6.0);
    let task = d.put(1, desk, "task", "T");
    let late = event(&mut d, "Late", "Timer");
    run(&mut d.s, "container.add_member", json!({"page": 1, "ids": [late], "container": till}));
    attach(&mut d, late, task, true);
    let out = d.export();
    assert_eq!(outline(out.with_id(&format!("process_1_{shop}"))), "process [task T, boundaryEvent Late]");
}

/// A throwing event is never attached in the file.
#[test]
fn a_throwing_event_on_an_activity_stands_beside_it() {
    let mut d = Drawing::new();
    let task = d.drop(1, "task", "T");
    let done = event(&mut d, "Done", "Message");
    d.say(1, done, "BpmnEventType", "Intermediate (Throwing)");
    attach(&mut d, done, task, true);
    let out = d.export();
    assert_eq!(kind(out.node("Done")), "intermediateThrowEvent [messageEventDefinition]");
    out.assert_noted("bpmn_write_kind_changed", 1, &["Done: attached event, saved beside its activity"]);
}
