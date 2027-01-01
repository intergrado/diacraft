//! What the commands say to a flow that BPMN forbids (`docs/commands/connectors.md`): the refusal of each command, which leaves the drawing as it is, what
//! a program may do all the same, and what is never refused.

use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::solutions::process_graph::tasks;
use crate::support::native_common::Dir;
use crate::{run, snapshot};

const ADD: &str = "connector.add";
const AUTOCONNECT: &str = "connector.autoconnect";
const RECONNECT: &str = "connector.reconnect";
const REVERSE: &str = "connector.reverse_ends";
const OUT_OF_END: &str = "No sequence flow leaves an end event. For a message to another pool, set its result to Message and draw a message flow.";
const INTO_START: &str = "No sequence flow leads into a start event.";

/// A pool of one lane with its middle `y` from the bottom of the page.
#[derive(Clone, Copy)]
struct Pool {
    frame: u64,
    lane: u64,
    y: f64,
}

/// A drawing of one page.
struct Drawing {
    s: Session,
}

impl Drawing {
    fn new() -> Drawing {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        Drawing { s }
    }

    fn run(&mut self, command: &str, params: Value) -> Value {
        run(&mut self.s, command, params)
    }

    /// The master `bpmn.<master>` with its middle at a place in inches.
    fn put(&mut self, master: &str, x: f64, y: f64) -> u64 {
        let master = format!("bpmn.{master}");
        id(&self.run("shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}))["id"])
    }

    /// The master in the pool, `x` from the left of the page.
    fn put_in(&mut self, pool: Pool, master: &str, x: f64) -> u64 {
        let shape = self.put(master, x, pool.y);
        self.join(shape, pool.lane);
        shape
    }

    /// Makes the shape a member of the container.
    fn join(&mut self, shape: u64, container: u64) {
        self.run("container.add_member", json!({"ids": [shape], "container": container}));
    }

    /// Two pools, one above the other.
    fn pools(&mut self) -> [Pool; 2] {
        let frames = [6.5, 2.5].map(|y| (self.put("pool", 5.0, y), y));
        let told = self.run("swimlane.info", json!({"page": 1}));
        frames.map(|(frame, y)| {
            let structure = told["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == frame).unwrap();
            Pool { frame, lane: id(&structure["lanes"][0]["id"]), y }
        })
    }

    fn say(&mut self, shape: u64, row: &str, value: impl Into<Value>) {
        let value: Value = value.into();
        self.run("shapedata.set", json!({"id": shape, "row": row, "value": value}));
    }

    fn cell(&mut self, shape: u64, name: &str) -> Value {
        self.run("sheet.cell", json!({"page": 1, "id": shape, "cell": name}))["value"].clone()
    }

    fn number(&mut self, shape: u64, name: &str) -> f64 {
        self.cell(shape, name).as_f64().unwrap_or_else(|| panic!("{name} of {shape} is no number"))
    }

    /// The kind that the rows of a flow say.
    fn kind(&mut self, flow: u64) -> Value {
        self.cell(flow, "Prop.BpmnConnectingObjectType")
    }

    /// Draws a flow with the Connector tool. → its kind and its `ID`.
    #[track_caller]
    fn drawn(&mut self, from: u64, to: u64) -> (String, u64) {
        let told = self.run(ADD, drag(from, to));
        (told["flow"].as_str().unwrap_or_else(|| panic!("no flow in {told}")).to_owned(), id(&told["id"]))
    }

    /// Runs a command that is to be refused for what BPMN says. → the error. Nothing of the drawing is changed: no shape, no undo step.
    #[track_caller]
    fn error(&mut self, command: &str, params: Value) -> EngineError {
        let (before, is_dirty) = (snapshot(&self.s), self.s.is_dirty());
        let error = match self.s.execute(command, &params) {
            Ok(told) => panic!("{command} {params} is not refused: {told}"),
            Err(error) => error,
        };
        assert_eq!(snapshot(&self.s), before, "{command} {params}: the drawing stays as it is");
        assert_eq!(self.s.is_dirty(), is_dirty, "{command} {params}: the unsaved mark stays as it is");
        error
    }

    /// [`Drawing::error`]. → the reason.
    #[track_caller]
    fn refused(&mut self, command: &str, params: Value) -> &'static str {
        match self.error(command, params) {
            EngineError::FlowForbidden { reason, .. } => reason,
            other => panic!("{command}: {other}"),
        }
    }

    /// The flow master `master` with its begin on the shape `from` and its end loose.
    fn flow_from(&mut self, master: &str, from: u64) -> u64 {
        let flow = self.put(master, 0.5, 0.5);
        self.run(RECONNECT, moved(flow, "begin", json!({"id": from})));
        flow
    }

    /// The shapes that the two ends of the flow are at, as `bpmn.graph` tells them.
    fn ends(&mut self, flow: u64) -> [Value; 2] {
        let told = self.run("bpmn.graph", json!({"page": 1}));
        let flows = told["flows"].as_array().unwrap();
        let of = flows.iter().find(|told| told["shape"] == flow).unwrap_or_else(|| panic!("{flow} is no flow of {told}"));
        [of["from"].clone(), of["to"].clone()]
    }

    fn undo_steps(&self) -> usize {
        self.s.history().unwrap().undo_len()
    }
}

fn id(told: &Value) -> u64 {
    told.as_u64().unwrap_or_else(|| panic!("{told} is no id"))
}

/// The parameters of a drag with the Connector tool from one place to another.
fn dragged(from: Value, to: Value) -> Value {
    json!({"from": from, "to": to, "page": 1, "context": "tool"})
}

/// [`dragged`] from the shape `from` to the shape `to`.
fn drag(from: u64, to: u64) -> Value {
    dragged(json!({"id": from}), json!({"id": to}))
}

/// The parameters that put the end `end` of the flow on `target`.
fn moved(flow: u64, end: &str, target: Value) -> Value {
    json!({"id": flow, "end": end, "target": target})
}

/// The parameters of a click on the arrow on the right of `from`.
fn click(from: u64) -> Value {
    json!({"from": from, "direction": "right", "existing": true, "page": 1})
}

/// `params` of a program that lets BPMN be.
fn unchecked(mut params: Value) -> Value {
    params["bpmn_check"] = json!(false);
    params
}

#[test]
fn no_flow_is_drawn_into_a_start_or_out_of_an_end() {
    let mut d = Drawing::new();
    let [task, start, end] = [("task", 1.0), ("start-event", 3.0), ("end-event", 5.0)].map(|(master, x)| d.put(master, x, 4.0));
    assert_eq!(d.refused(ADD, drag(task, start)), "into_start");
    assert_eq!(d.refused(ADD, drag(end, task)), "out_of_end");
    assert_eq!(d.drawn(start, end).0, "sequence");
}

/// What a program is told beside the words, and what a person reads.
#[test]
fn the_error_names_the_reason_the_kind_and_the_two_shapes() {
    let mut d = Drawing::new();
    let (end, task) = (d.put("end-event", 2.0, 4.0), d.put("task", 5.0, 4.0));
    let error = d.error(ADD, drag(end, task));
    assert_eq!(error.to_string(), format!("`{ADD}` failed: {OUT_OF_END}"));
    let fields = Value::Object(error.fields().expect("the error has fields"));
    assert_eq!(fields, json!({"reason": "out_of_end", "kind": "sequence", "from": end, "to": task}));
    let loose = d.error(ADD, dragged(json!({"id": end}), json!({"x": 7, "y": 4})));
    assert_eq!(Value::Object(loose.fields().unwrap())["to"], json!(null), "a loose end is no shape");
    let made = d.error(AUTOCONNECT, json!({"from": end, "direction": "up"}));
    assert_eq!(Value::Object(made.fields().unwrap())["to"], json!(null), "nor is one that the command was to make");
    // In a batch the words say which step it was, and the fields stay.
    let step = json!({"command": ADD, "params": drag(end, task)});
    let batch = d.error("command.batch", json!({"commands": [step]}));
    assert!(batch.to_string().contains(&format!("batch step 0 (`{ADD}`) failed")), "{batch}");
    assert_eq!(Value::Object(batch.fields().unwrap()), fields);
}

/// No message flow leaves a gateway.
#[test]
fn no_flow_is_drawn_from_a_gateway_to_another_pool() {
    let mut d = Drawing::new();
    let [here, there] = d.pools();
    let (gateway, task) = (d.put_in(here, "gateway", 4.0), d.put_in(there, "task", 4.0));
    assert_eq!(d.refused(ADD, drag(gateway, task)), "crosses_pool");
}

#[test]
fn a_flow_stays_on_its_side_of_the_edge_of_a_sub_process() {
    let mut d = Drawing::new();
    let sub_process = d.put("expanded-sub-process", 5.0, 6.0);
    let (inside, outside) = (d.put("task", 5.0, 6.0), d.put("task", 1.0, 1.0));
    d.join(inside, sub_process);
    let edge = json!({"id": sub_process, "point": 1});
    assert_eq!(d.run(ADD, dragged(json!({"id": outside}), edge.clone()))["flow"], json!("sequence"));
    assert_eq!(d.refused(ADD, drag(outside, inside)), "crosses_subprocess");
    assert_eq!(d.refused(ADD, dragged(edge, json!({"id": inside}))), "crosses_subprocess");
}

#[test]
fn an_event_on_the_edge_of_a_sub_process_joins_what_is_outside_to_what_is_inside() {
    let mut d = Drawing::new();
    let sub_process = d.put("expanded-sub-process", 5.0, 6.0);
    let (inside, outside) = (d.put("task", 5.0, 6.0), d.put("task", 1.0, 1.0));
    d.join(inside, sub_process);
    let [start, end] = [("start-event", "left"), ("end-event", "right")].map(|(master, edge)| {
        let event = d.put(master, 5.0, 1.0);
        d.run("container.attach_edge", json!({"id": event, "container": sub_process, "edge": edge}));
        event
    });
    for (from, to) in [(outside, start), (start, inside), (inside, end), (end, outside)] {
        assert_eq!(d.drawn(from, to).0, "sequence", "{from} to {to}");
    }
    assert_eq!(d.refused(ADD, drag(inside, start)), "into_start");
    assert_eq!(d.refused(ADD, drag(start, outside)), "crosses_subprocess");
    assert_eq!(d.refused(ADD, drag(end, inside)), "out_of_end");
}

#[test]
fn a_flow_leaves_an_event_on_the_edge_of_a_task_and_none_leads_into_it() {
    let mut d = Drawing::new();
    let (task, other) = (d.put("task", 3.0, 5.0), d.put("task", 6.0, 3.0));
    let event = d.put("intermediate-event", 3.0, 3.0);
    d.say(event, "BpmnTriggerOrResult", "Timer");
    d.run("container.attach_edge", json!({"id": event, "container": task, "edge": "bottom"}));
    assert_eq!(d.refused(ADD, drag(other, event)), "into_attached_event");
    assert_eq!(d.drawn(event, other).0, "sequence");
}

#[test]
fn an_event_sub_process_has_no_flow() {
    let mut d = Drawing::new();
    let task = d.put("task", 1.0, 1.0);
    for (master, y, point) in [("expanded-sub-process", 6.0, json!(1)), ("sub-process", 2.0, json!(null))] {
        let sub_process = d.put(master, 5.0, y);
        d.say(sub_process, "BpmnBoundaryType", "Event");
        assert_eq!(d.refused(ADD, dragged(json!({"id": task}), json!({"id": sub_process, "point": point}))), "event_subprocess", "{master}");
    }
}

/// An event-based gateway.
fn event_gateway(d: &mut Drawing, x: f64, y: f64) -> u64 {
    let gateway = d.put("gateway", x, y);
    d.say(gateway, "BpmnExclusiveType", "Event");
    gateway
}

#[test]
fn an_event_based_gateway_leads_to_messages_or_to_receive_tasks() {
    let mut d = Drawing::new();
    let gateway = event_gateway(&mut d, 1.0, 4.0);
    let [receives, by_hand, message] = [("task", 6.0), ("task", 4.0), ("intermediate-event", 2.0)].map(|(master, y)| d.put(master, 5.0, y));
    d.say(receives, "BpmnTaskType", "Receive");
    d.say(by_hand, "BpmnTaskType", "User");
    d.say(message, "BpmnTriggerOrResult", "Message");
    assert_eq!(d.refused(ADD, drag(gateway, by_hand)), "event_gateway_target");
    assert_eq!(d.drawn(gateway, receives).0, "sequence");
    assert_eq!(d.refused(ADD, drag(gateway, message)), "event_gateway_mix");
}

/// What the new event waits for is said next.
#[test]
fn an_arrow_of_an_event_based_gateway_makes_an_event_and_no_gateway() {
    let mut d = Drawing::new();
    let gateway = event_gateway(&mut d, 2.0, 4.0);
    let arrow = |master: &str| json!({"from": gateway, "direction": "right", "master": master});
    assert_eq!(d.refused(AUTOCONNECT, arrow("bpmn.gateway")), "event_gateway_target");
    let told = d.run(AUTOCONNECT, arrow("bpmn.intermediate-event"));
    assert_eq!((&told["flow"], told.get("notes")), (&json!("sequence"), None), "{told}");
    assert_eq!(d.cell(id(&told["id"]), "Prop.BpmnTriggerOrResult"), json!("None"));
    // A copy of the gateway is a gateway.
    assert_eq!(d.refused(AUTOCONNECT, json!({"from": gateway, "direction": "down"})), "event_gateway_target");
}

#[test]
fn a_link_event_has_a_flow_in_or_a_flow_out() {
    let mut d = Drawing::new();
    let [task, link, other] = [("task", 1.0), ("intermediate-event", 4.0), ("task", 7.0)].map(|(master, x)| d.put(master, x, 4.0));
    d.say(link, "BpmnTriggerOrResult", "Link");
    assert_eq!(d.refused(ADD, drag(task, link)), "into_catching_link");
    for (row, word) in [("BpmnEventType", "Intermediate (Throwing)"), ("BpmnTriggerOrResult", "Link")] {
        d.say(link, row, word);
    }
    assert_eq!(d.drawn(task, link).0, "sequence");
    assert_eq!(d.refused(ADD, drag(link, other)), "link_both_ways");
}

#[test]
fn the_end_of_a_message_flow_goes_to_another_pool_and_to_what_takes_a_message() {
    let mut d = Drawing::new();
    let [here, there] = d.pools();
    let (task, beside) = (d.put_in(here, "task", 3.0), d.put_in(here, "task", 5.0));
    let [start, by_message, end, gateway] =
        [("start-event", 2.5), ("start-event", 3.5), ("end-event", 4.5), ("gateway", 6.0)].map(|(master, x)| d.put_in(there, master, x));
    d.say(by_message, "BpmnTriggerOrResult", "Message");
    let flow = d.flow_from("message-flow", task);
    for (target, reason) in [
        (json!({"id": beside}), Some("same_pool")),
        (json!({"id": here.frame, "point": 1}), Some("same_pool")),
        (json!({"id": there.frame, "point": 1}), None),
        (json!({"id": start}), Some("event_without_message")),
        (json!({"id": by_message}), None),
        (json!({"id": end}), Some("message_into_end")),
        (json!({"id": gateway}), Some("not_a_message_end")),
    ] {
        let params = moved(flow, "end", target.clone());
        match reason {
            Some(reason) => assert_eq!(d.refused(RECONNECT, params), reason, "{target}"),
            None => assert_eq!(d.run(RECONNECT, params)["end"]["id"], target["id"]),
        }
    }
    let error = d.error(RECONNECT, moved(flow, "end", json!({"id": beside})));
    let fields = Value::Object(error.fields().unwrap());
    assert_eq!(fields, json!({"reason": "same_pool", "kind": "message", "from": task, "to": beside}));
}

#[test]
fn what_is_in_no_pool_is_outside_every_pool() {
    let mut d = Drawing::new();
    let [here, _] = d.pools();
    let (task, free, other) = (d.put_in(here, "task", 4.0), d.put("task", 2.0, 4.5), d.put("task", 6.0, 4.5));
    let to_free = |flow: u64| moved(flow, "end", json!({"id": free}));
    let message = d.flow_from("message-flow", task);
    assert_eq!(d.run(RECONNECT, to_free(message))["end"]["id"], json!(free));
    let sequence = d.flow_from("sequence-flow", task);
    assert_eq!(d.refused(RECONNECT, to_free(sequence)), "crosses_pool");
    let message = d.flow_from("message-flow", other);
    assert_eq!(d.refused(RECONNECT, to_free(message)), "same_pool");
}

/// An end put back where it is, and one let go on the paper, are asked nothing.
#[test]
fn an_end_put_back_or_let_go_is_never_refused() {
    let mut d = Drawing::new();
    let (task, start) = (d.put("task", 2.0, 4.0), d.put("start-event", 5.0, 4.0));
    let flow = d.flow_from("sequence-flow", task);
    d.run(RECONNECT, unchecked(moved(flow, "end", json!({"id": start}))));
    assert_eq!(d.refused(RECONNECT, moved(flow, "begin", json!({"id": start}))), "into_start");
    let back = d.run(RECONNECT, moved(flow, "end", json!({"id": start})));
    assert_eq!((&back["end"]["id"], back.get("notes")), (&json!(start), None), "{back}");
    let let_go = d.run(RECONNECT, moved(flow, "end", json!({"x": 7, "y": 4})));
    assert_eq!((&let_go["end"], let_go.get("notes")), (&json!(null), None), "{let_go}");
}

#[test]
fn a_flow_that_may_not_run_the_other_way_stays_and_the_others_turn() {
    let mut d = Drawing::new();
    let [start, task, other] = [("start-event", 1.0), ("task", 3.0), ("task", 6.0)].map(|(master, x)| d.put(master, x, 4.0));
    let (stays, turns) = (d.drawn(start, task).1, d.drawn(task, other).1);
    let error = d.error(REVERSE, json!({"id": stays}));
    assert_eq!(error.to_string(), format!("`{REVERSE}` failed: {INTO_START}"));
    assert_eq!(Value::Object(error.fields().unwrap()), json!({"reason": "into_start", "kind": "sequence", "from": task, "to": start}));
    let steps = d.undo_steps();
    let told = d.run(REVERSE, json!({"ids": [stays, turns]}));
    assert_eq!((&told["ids"], &told["forbidden"]), (&json!([turns]), &json!([{"id": stays, "reason": "into_start"}])), "{told}");
    let says = told["says"].as_str().unwrap();
    assert!(says.ends_with(&format!(" The BPMN flow {stays} was not reversed. {INTO_START}")), "{says}");
    assert_eq!(d.undo_steps(), steps + 1);
    assert_eq!((d.ends(stays), d.ends(turns)), ([json!(start), json!(task)], [json!(other), json!(task)]));
    // With none to refuse, the answer has no such list.
    assert_eq!(d.run(REVERSE, json!({"id": turns})).get("forbidden"), None);
}

/// The menu asks, and a value written in the Shape Data is never refused.
#[test]
fn the_menu_of_a_flow_keeps_to_the_kinds_that_bpmn_allows() {
    let mut d = Drawing::new();
    let [here, there] = d.pools();
    let (task, beside, far) = (d.put_in(here, "task", 3.0), d.put_in(here, "task", 6.0), d.put_in(there, "task", 3.0));
    let choose = |flow: u64, row: &str| json!({"page": 1, "id": flow, "row": row});
    let flow = d.drawn(task, beside).1;
    assert_eq!(d.refused("shape.run_action", choose(flow, "MessageFlow")), "same_pool");
    let told = d.run("shape.actions", json!({"page": 1, "id": flow}));
    let item = told["items"].as_array().unwrap().iter().find(|item| item["row"] == "MessageFlow").unwrap();
    assert_eq!(item["enabled"], json!(true), "the item can be chosen, and the refusal says why it is not done: {item}");
    let message = d.drawn(task, far).1;
    assert_eq!(d.kind(message), json!("Message Flow"));
    assert_eq!(d.refused("shape.run_action", choose(message, "SequenceFlow")), "crosses_pool");
    // The kind that it has, and an association, are free.
    for row in ["MessageFlow", "Association"] {
        d.run("shape.run_action", choose(message, row));
    }
    assert_eq!(d.kind(message), json!("Association"));
    d.say(flow, "BpmnConnectingObjectType", "Message Flow");
    assert_eq!(d.kind(flow), json!("Message Flow"));
}

/// A sequence flow from a task of one pool to a task of another, which only the Shape Data makes. → the pools, the two tasks and the flow.
fn crossing(d: &mut Drawing) -> ([Pool; 2], [u64; 2], u64) {
    let pools = d.pools();
    let tasks = pools.map(|pool| d.put_in(pool, "task", 3.0));
    let flow = d.drawn(tasks[0], tasks[1]).1;
    d.say(flow, "BpmnConnectingObjectType", "Sequence Flow");
    (pools, tasks, flow)
}

/// What is never refused, and the one command that then asks again.
#[test]
fn a_forbidden_flow_of_a_file_is_opened_saved_pasted_and_undone() {
    let mut d = Drawing::new();
    let ([_, there], [task, far], flow) = crossing(&mut d);
    let dir = Dir::new();
    for name in ["crossing.vsdx", "crossing.diacraft"] {
        d.run("file.save_as", json!({"path": dir.path(name)}));
        d = Drawing { s: Session::isolated() };
        d.run("file.open", json!({"path": dir.path(name)}));
        assert_eq!((d.kind(flow), d.ends(flow)), (json!("Sequence Flow"), [json!(task), json!(far)]), "{name}");
    }
    let whole = json!({"ids": [task, far, flow], "page": 1});
    let flows = |d: &mut Drawing| d.run("bpmn.graph", json!({"page": 1}))["flows"].as_array().unwrap().len();
    d.run("shape.duplicate", whole.clone());
    assert_eq!(flows(&mut d), 2, "duplicated");
    d.run("edit.copy", whole);
    d.run("edit.paste", json!({"page": 1}));
    assert_eq!(flows(&mut d), 3, "pasted");
    for (command, left) in [("edit.undo", 2), ("edit.undo", 1), ("edit.redo", 2), ("edit.redo", 3)] {
        d.run(command, json!({}));
        assert_eq!(flows(&mut d), left, "{command}");
    }
    let beside = d.put_in(there, "task", 6.0);
    assert_eq!(d.refused(RECONNECT, moved(flow, "end", json!({"id": beside}))), "crosses_pool");
}

/// A task goes to another pool with its flow, and comes back.
#[test]
fn a_task_moved_to_another_pool_keeps_its_flow() {
    let mut d = Drawing::new();
    let [here, there] = d.pools();
    let (task, beside) = (d.put_in(here, "task", 3.0), d.put_in(here, "task", 6.0));
    let flow = d.drawn(task, beside).1;
    let down = there.y - here.y;
    for dy in [down, -down] {
        d.run("shape.move", json!({"ids": [beside], "dx": 0, "dy": dy, "page": 1}));
        assert_eq!((d.kind(flow), d.ends(flow)), (json!("Sequence Flow"), [json!(task), json!(beside)]), "{dy}");
    }
}

#[test]
fn a_forbidden_flow_is_mended_end_by_end() {
    let mut d = Drawing::new();
    let ([here, _], [task, _], flow) = crossing(&mut d);
    let beside = d.put_in(here, "task", 6.0);
    assert_eq!(d.run(RECONNECT, moved(flow, "end", json!({"x": 5, "y": 4.5})))["end"], json!(null));
    d.run(RECONNECT, moved(flow, "end", json!({"id": beside})));
    assert_eq!(d.ends(flow), [json!(task), json!(beside)]);
}

/// Two tasks six inches apart and the flow between them, whose middle is at (5, 5).
fn level(d: &mut Drawing) -> ([u64; 2], u64) {
    let tasks = [2.0, 8.0].map(|x| d.put("task", x, 5.0));
    let flow = d.drawn(tasks[0], tasks[1]).1;
    (tasks, flow)
}

/// The parameters of a drop of the master `bpmn.<master>` on the middle of [`level`]'s flow.
fn on_flow(master: &str) -> Value {
    json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": 1, "x": 5, "y": 5})
}

/// A shape that no flow joins.
#[test]
fn a_shape_that_a_flow_may_not_join_does_not_split_it() {
    let mut d = Drawing::new();
    let ([from, to], flow) = level(&mut d);
    let told = d.run("shape.drop", on_flow("text-annotation"));
    let notes = told["notes"].as_array().unwrap_or_else(|| panic!("no notes in {told}"));
    assert!(told["id"].is_u64() && told.get("split").is_none(), "{told}");
    assert!(notes.len() == 1 && notes[0].as_str().unwrap().contains("not split: A sequence flow joins events"), "{told}");
    assert_eq!(d.ends(flow), [json!(from), json!(to)]);
}

/// An end event has a way in and no way out: the second part is asked about too, and a move as a drop.
#[test]
fn a_shape_that_one_part_of_a_flow_may_not_join_does_not_split_it() {
    let mut d = Drawing::new();
    let end = d.put("end-event", 5.0, 2.0);
    let ([from, to], flow) = level(&mut d);
    let told = d.run("shape.move", json!({"ids": [end], "dx": 0, "dy": 3, "page": 1}));
    assert!(told.get("split").is_none() && told["notes"][0].as_str().unwrap().contains(OUT_OF_END), "{told}");
    assert_eq!(d.ends(flow), [json!(from), json!(to)]);
}

/// A shape that both parts may join.
#[test]
fn a_gateway_let_go_on_a_flow_splits_it_into_two_of_its_kind() {
    let mut d = Drawing::new();
    let ([from, to], flow) = level(&mut d);
    let steps = d.undo_steps();
    let told = d.run("shape.drop", on_flow("gateway"));
    let (gateway, added) = (id(&told["id"]), id(&told["split"]["added"]));
    assert_eq!((&told["split"]["cut"], told.get("notes")), (&json!(flow), None), "{told}");
    assert_eq!((d.ends(flow), d.ends(added)), ([json!(from), json!(gateway)], [json!(gateway), json!(to)]));
    assert_eq!([flow, added].map(|flow| d.kind(flow)), [json!("Sequence Flow"), json!("Sequence Flow")]);
    assert_eq!(d.undo_steps(), steps + 1);
}

/// A shape that is no BPMN element splits a flow as it splits any connector.
#[test]
fn a_plain_shape_splits_a_flow() {
    let mut d = Drawing::new();
    level(&mut d);
    let told = d.run("shape.drop", json!({"master": "rectangle", "page": 1, "x": 5, "y": 5}));
    assert!(told["split"].is_object(), "{told}");
}

/// A flow master is glued to nothing where it is let go, so none is refused.
#[test]
fn a_flow_let_go_on_two_shapes_lands_with_its_ends_loose() {
    let mut d = Drawing::new();
    d.put("end-event", 4.5, 5.0);
    d.put("start-event", 5.5, 5.0);
    let flow = d.put("sequence-flow", 5.0, 5.0);
    assert_eq!(d.ends(flow), [json!(null), json!(null)]);
}

#[test]
fn an_arrow_passes_over_a_shape_that_no_flow_joins() {
    let mut d = Drawing::new();
    let (end, task) = (d.put("end-event", 1.0, 6.0), d.put("task", 4.0, 6.0));
    let to_the_right = |from: u64| json!({"from": from, "direction": "right", "page": 1});
    assert_eq!(d.run("connector.neighbour", to_the_right(end))["neighbour"], json!(null));
    assert_eq!(d.refused(AUTOCONNECT, click(end)), "out_of_end");
    // The start event is nearer, and the task beyond it is what the arrow joins.
    let (from, start, beyond) = (d.put("task", 1.0, 3.0), d.put("start-event", 3.0, 3.0), d.put("task", 5.0, 3.0));
    assert_eq!(d.run("connector.neighbour", to_the_right(from))["neighbour"], json!(beyond));
    let told = d.run(AUTOCONNECT, click(from));
    assert_eq!((&told["created"], &told["id"], &told["flow"]), (&json!(false), &json!(beyond), &json!("sequence")), "{told}");
    // A flowchart has no such rule, and the nearest shape is joined whatever it is.
    let plain = id(&d.run("shape.drop", json!({"master": "rectangle", "page": 1, "x": 1, "y": 3}))["id"]);
    assert_eq!(d.run("connector.neighbour", to_the_right(plain))["neighbour"], json!(start));
    let to_the_left = json!({"from": task, "direction": "left", "page": 1});
    assert_eq!(d.run("connector.neighbour", to_the_left)["neighbour"], json!(end), "a flow leads into an end event");
}

#[test]
fn a_shape_that_an_arrow_makes_past_the_edge_of_the_pool_is_joined_and_the_answer_says_where_it_is() {
    let mut d = Drawing::new();
    let [pool, _] = d.pools();
    let right = d.number(pool.frame, "PinX") + d.number(pool.frame, "Width") / 2.0;
    let task = d.put_in(pool, "task", right - 0.6);
    let told = d.run(AUTOCONNECT, json!({"from": task, "direction": "right", "master": "bpmn.task"}));
    assert_eq!((&told["flow"], &told["notes"]), (&json!("sequence"), &json!(["The new shape lies outside the pool."])), "{told}");
}

/// A shape that an arrow makes in a pool is in the pool, as one that is dropped there: the flow that follows it is a sequence flow too.
#[test]
fn a_shape_that_an_arrow_makes_in_a_pool_is_a_member_of_it() {
    let mut d = Drawing::new();
    let [pool, _] = d.pools();
    let task = d.put_in(pool, "task", 3.0);
    let mut from = task;
    for asked in [json!({"direction": "right"}), json!({"direction": "right", "master": "bpmn.gateway"})] {
        let mut params = asked.clone();
        params["from"] = json!(from);
        let told = d.run(AUTOCONNECT, params);
        assert_eq!((&told["flow"], told.get("notes")), (&json!("sequence"), None), "{asked}: {told}");
        from = id(&told["id"]);
    }
    assert_eq!(d.drawn(from, task).0, "sequence", "back to the first task");
    let graph = d.run("bpmn.graph", json!({"page": 1}));
    let made = graph["elements"].as_array().unwrap().iter().find(|element| element["shape"] == from).unwrap();
    assert_eq!(made["lane"], json!(pool.lane), "{made}");
}

/// For each of the four commands: the flow is made, and the words are a note.
#[test]
fn a_program_may_pass() {
    let mut d = Drawing::new();
    let [start, task, end] = [("start-event", 1.0), ("task", 3.0), ("end-event", 6.0)].map(|(master, x)| d.put(master, x, 4.0));
    let told = d.run(ADD, unchecked(drag(end, task)));
    assert_eq!((&told["flow"], &told["notes"]), (&json!("sequence"), &json!([OUT_OF_END])), "{told}");
    let flow = id(&told["id"]);
    assert_eq!(d.kind(flow), json!("Sequence Flow"));
    let told = d.run(RECONNECT, unchecked(moved(flow, "end", json!({"id": start}))));
    assert_eq!((&told["end"]["id"], &told["notes"]), (&json!(start), &json!([INTO_START])), "{told}");
    let into_task = d.drawn(start, task).1;
    let told = d.run(REVERSE, unchecked(json!({"id": into_task})));
    assert_eq!((&told["ids"], &told["notes"], told.get("forbidden")), (&json!([into_task]), &json!([INTO_START]), None), "{told}");
    for mut asked in [json!({"direction": "up"}), json!({"direction": "down", "master": "bpmn.task"}), json!({"direction": "left", "to": task})] {
        asked["from"] = json!(end);
        let told = d.run(AUTOCONNECT, unchecked(asked.clone()));
        assert_eq!((&told["flow"], &told["notes"]), (&json!("sequence"), &json!([OUT_OF_END])), "{asked}: {told}");
    }
    let told = d.run(AUTOCONNECT, unchecked(click(end)));
    assert_eq!((&told["created"], &told["notes"]), (&json!(true), &json!([OUT_OF_END])), "{told}");
}

#[test]
fn a_word_for_bpmn_check_that_is_no_boolean_is_refused() {
    let mut d = Drawing::new();
    let (from, to) = (d.put("task", 2.0, 4.0), d.put("task", 5.0, 4.0));
    let flow = d.drawn(from, to).1;
    for (command, mut params) in
        [(ADD, drag(from, to)), (AUTOCONNECT, click(from)), (RECONNECT, moved(flow, "end", json!({"id": to}))), (REVERSE, json!({"id": flow}))]
    {
        params["bpmn_check"] = json!("no");
        assert!(matches!(d.error(command, params), EngineError::BadParams { .. }), "{command}");
    }
}

/// An end event has no way out, whatever the other end will be.
#[test]
fn a_flow_to_the_paper_is_asked_about_its_one_shape() {
    let mut d = Drawing::new();
    let (end, data) = (d.put("end-event", 2.0, 4.0), d.put("data-object", 2.0, 2.0));
    let to_paper = |from: u64| dragged(json!({"id": from}), json!({"x": 6, "y": 4}));
    assert_eq!(d.refused(ADD, to_paper(end)), "out_of_end");
    let told = d.run(ADD, to_paper(data));
    assert_eq!((&told["flow"], &told["end"]), (&json!("association"), &json!(null)), "{told}");
}

/// What stays with the check of the diagram.
#[test]
fn a_loop_a_message_from_a_receive_task_and_an_association_of_any_two_are_made() {
    let mut d = Drawing::new();
    let [here, there] = d.pools();
    let (receives, other) = (d.put_in(here, "task", 3.0), d.put_in(there, "task", 3.0));
    let looped = d.run(ADD, dragged(json!({"id": receives, "point": 4}), json!({"id": receives, "point": 8})));
    assert_eq!(looped["flow"], json!("sequence"), "{looped}");
    d.say(receives, "BpmnTaskType", "Receive");
    assert_eq!(d.drawn(receives, other).0, "message");
    let end = d.put_in(here, "end-event", 6.0);
    let papers = [2.0, 6.0].map(|x| d.put("data-object", x, 4.5));
    for (from, to) in [(end, json!({"id": here.frame, "point": 1})), (papers[0], json!({"id": papers[1]}))] {
        let flow = d.flow_from("association", from);
        assert_eq!(d.run(RECONNECT, moved(flow, "end", to.clone()))["end"]["id"], to["id"]);
    }
}

/// A drawing that has just been saved is not marked as changed by a command that is refused.
#[test]
fn a_refusal_leaves_a_saved_drawing_saved() {
    let mut d = Drawing::new();
    let (start, task) = (d.put("start-event", 2.0, 4.0), d.put("task", 5.0, 4.0));
    let flow = d.drawn(start, task).1;
    let dir = Dir::new();
    d.run("file.save_as", json!({"path": dir.path("saved.diacraft")}));
    for (command, params) in [
        (ADD, drag(task, start)),
        (AUTOCONNECT, json!({"from": task, "direction": "left", "to": start})),
        (AUTOCONNECT, json!({"from": task, "direction": "up", "master": "bpmn.start-event"})),
        (RECONNECT, moved(flow, "end", json!({"id": start}))),
        (REVERSE, json!({"id": flow})),
        ("shape.run_action", json!({"page": 1, "id": flow, "row": "MessageFlow"})),
    ] {
        d.refused(command, params);
        assert!(!d.s.is_dirty(), "{command}");
    }
}

/// A page that is not read as a process.
#[test]
fn a_page_of_too_many_shapes_is_not_tested_and_the_answer_says_so() {
    let dir = Dir::new();
    let mut d = Drawing { s: Session::isolated() };
    d.run("file.open", json!({"path": dir.write("5001.vsdx", &tasks(5_001))}));
    let told = d.run(ADD, dragged(json!({"x": 1, "y": 1}), json!({"x": 3, "y": 1})));
    assert_eq!((&told["flow"], &told["notes"]), (&json!("sequence"), &json!(["This page is too large for the BPMN check of flows."])), "{told}");
}

/// The four commands on a flowchart.
#[test]
fn a_drawing_without_bpmn_shapes_is_told_nothing_of_flows() {
    let mut d = Drawing::new();
    let [from, to] = [2.0, 5.0].map(|x| id(&d.run("shape.drop", json!({"master": "process", "page": 1, "x": x, "y": 4}))["id"]));
    let added = d.run(ADD, drag(from, to));
    let line = id(&added["id"]);
    let arrow = d.run(AUTOCONNECT, json!({"from": to, "direction": "right"}));
    assert_eq!((&added["flow"], &arrow["flow"]), (&json!(null), &json!(null)), "{added} {arrow}");
    let put = d.run(RECONNECT, moved(line, "end", json!({"id": arrow["id"]})));
    let turned = d.run(REVERSE, json!({"id": line}));
    for told in [added, arrow, put, turned] {
        assert!(told.get("notes").is_none() && told.get("forbidden").is_none(), "{told}");
    }
}
