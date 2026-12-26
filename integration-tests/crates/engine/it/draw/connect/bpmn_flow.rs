//! What the Connector tool and AutoConnect draw on a BPMN page: a flow of the right kind, with its look, its rows and its menu, in the drawing and in the files
//! it is saved as; and the plain connector everywhere else.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{run, snapshot};

const MESSAGE_WORDS: &str = "Drawn as a message flow, since the two shapes are in different pools.";
const ASSOCIATION_WORDS: &str = "Drawn as an association.";
/// The rows of the menu that say the kind.
const KINDS: [&str; 3] = ["SequenceFlow", "MessageFlow", "Association"];

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s
}

fn id_at(told: &Value, key: &str) -> u64 {
    told[key].as_u64().unwrap_or_else(|| panic!("no {key} in {told}"))
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u64 {
    id_at(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y})), "id")
}

/// The Connector tool from the shape `from` to the shape `to`.
fn tool(s: &mut Session, from: u64, to: u64) -> Value {
    run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}, "page": 1, "context": "tool"}))
}

fn cell(s: &mut Session, id: u64, name: &str) -> Value {
    run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": name}))["value"].clone()
}

fn number(s: &mut Session, id: u64, name: &str) -> f64 {
    cell(s, id, name).as_f64().unwrap_or_else(|| panic!("{name} of {id} is no number"))
}

/// The line, the begin and the end of the connector.
fn look(s: &mut Session, id: u64) -> [f64; 3] {
    ["LinePattern", "BeginArrow", "EndArrow"].map(|name| number(s, id, name))
}

/// The kind and the direction that the rows say.
fn said(s: &mut Session, id: u64) -> [Value; 2] {
    ["Prop.BpmnConnectingObjectType", "Prop.BpmnDirection"].map(|name| cell(s, id, name))
}

/// The rows of the menu that have a tick, of those that say the kind.
fn ticked(s: &mut Session, id: u64) -> Vec<String> {
    let told = run(s, "shape.actions", json!({"page": 1, "id": id}));
    let items = told["items"].as_array().unwrap().iter();
    items
        .filter(|item| item["checked"] == true && KINDS.contains(&item["row"].as_str().unwrap()))
        .map(|item| item["row"].as_str().unwrap().to_owned())
        .collect()
}

/// The connector is the plain one of every other drawing: the answer says so, and it has no Shape Data, no category and no menu.
fn assert_plain(s: &mut Session, answer: &Value, connector: u64) {
    assert_eq!((answer.get("flow"), answer.get("notes")), (Some(&Value::Null), None), "{answer}");
    let told = run(s, "shapedata.list", json!({"page": 1, "id": connector}));
    assert_eq!(told["fields"], json!([]), "{told}");
    assert_ne!(cell(s, connector, "User.msvShapeCategories"), json!("Connecting Object"));
    assert_eq!(look(s, connector), [1.0, 0.0, 4.0]);
    assert!(ticked(s, connector).is_empty());
}

/// Two pools, one above the other. → the lane of each, and the height that its middle is at.
fn two_pools(s: &mut Session) -> [(u64, f64); 2] {
    let frames = [6.5, 2.5].map(|y| (drop_at(s, "bpmn.pool", 5.0, y), y));
    let told = run(s, "swimlane.info", json!({"page": 1}));
    frames.map(|(frame, y)| {
        let structure = told["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == frame).unwrap();
        (id_at(&structure["lanes"][0], "id"), y)
    })
}

/// A task in the lane `lane`, `x` from the left of the page.
fn task_in(s: &mut Session, (lane, y): (u64, f64), x: f64) -> u64 {
    let task = drop_at(s, "bpmn.task", x, y);
    run(s, "container.add_member", json!({"ids": [task], "container": lane}));
    task
}

/// The flow `shape` as `bpmn.graph` tells it.
fn in_graph(s: &mut Session, shape: u64) -> Value {
    let told = run(s, "bpmn.graph", json!({"page": 1}));
    told["flows"].as_array().unwrap().iter().find(|flow| flow["shape"] == shape).unwrap_or_else(|| panic!("{shape} is no flow of {told}")).clone()
}

/// The rows are in the command's own undo step.
#[test]
fn two_tasks_are_joined_by_a_sequence_flow_in_one_undo_step() {
    let mut s = blank();
    let (from, to) = (drop_at(&mut s, "bpmn.task", 2.0, 4.0), drop_at(&mut s, "bpmn.task", 6.0, 4.0));
    let before = snapshot(&s);
    let answer = tool(&mut s, from, to);
    let flow = id_at(&answer, "id");
    assert_eq!((answer["flow"].as_str(), answer.get("notes")), (Some("sequence"), None), "{answer}");
    assert_eq!(said(&mut s, flow)[0], json!("Sequence Flow"));
    assert_eq!(cell(&mut s, flow, "User.msvShapeCategories"), json!("Connecting Object"));
    assert_eq!(look(&mut s, flow), [1.0, 0.0, 4.0]);
    let told = in_graph(&mut s, flow);
    assert_eq!((&told["kind"], &told["from"], &told["to"]), (&json!("sequence_flow"), &json!(from), &json!(to)), "{told}");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Add connector"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document(), before.document.as_ref(), "one step takes the flow away");
}

#[test]
fn two_tasks_in_two_pools_are_joined_by_a_message_flow_and_the_answer_says_so() {
    let mut s = blank();
    let [from, to] = two_pools(&mut s).map(|lane| task_in(&mut s, lane, 4.0));
    let answer = tool(&mut s, from, to);
    let flow = id_at(&answer, "id");
    assert_eq!((&answer["flow"], &answer["notes"]), (&json!("message"), &json!([MESSAGE_WORDS])), "{answer}");
    assert_eq!(said(&mut s, flow)[0], json!("Message Flow"));
    assert_eq!(look(&mut s, flow), [2.0, 20.0, 16.0]);
}

#[test]
fn a_note_and_a_data_object_are_joined_by_an_association() {
    let mut s = blank();
    let task = drop_at(&mut s, "bpmn.task", 2.0, 4.0);
    let (note, data) = (drop_at(&mut s, "bpmn.text-annotation", 6.0, 6.0), drop_at(&mut s, "bpmn.data-object", 6.0, 2.0));
    for (from, to, direction, end) in [(task, note, "None", 0.0), (data, task, "One", 3.0)] {
        let answer = tool(&mut s, from, to);
        let flow = id_at(&answer, "id");
        assert_eq!((&answer["flow"], &answer["notes"]), (&json!("association"), &json!([ASSOCIATION_WORDS])), "{answer}");
        assert_eq!(said(&mut s, flow), [json!("Association"), json!(direction)]);
        assert_eq!(look(&mut s, flow), [3.0, 0.0, end], "{direction}");
    }
}

/// With the event beside its activity: what an event attached to one changes is why a sequence flow is refused, and not the kind.
#[test]
fn a_catching_compensation_event_and_its_activity_are_joined_by_an_association() {
    let mut s = blank();
    let (event, activity) = (drop_at(&mut s, "bpmn.intermediate-event", 2.0, 4.0), drop_at(&mut s, "bpmn.task", 6.0, 4.0));
    run(&mut s, "shapedata.set", json!({"id": event, "row": "BpmnTriggerOrResult", "value": "Compensation"}));
    run(&mut s, "shapedata.set", json!({"id": activity, "row": "BpmnIsForCompensation", "value": true}));
    let answer = tool(&mut s, event, activity);
    assert_eq!(answer["flow"], json!("association"), "{answer}");
    let flow = id_at(&answer, "id");
    assert_eq!(said(&mut s, flow), [json!("Association"), json!("One")]);
}

#[test]
fn an_end_at_a_shape_that_is_no_element_gives_the_plain_connector() {
    let mut s = blank();
    let (one, other) = (drop_at(&mut s, "rectangle", 2.0, 2.0), drop_at(&mut s, "rectangle", 6.0, 2.0));
    let answer = tool(&mut s, one, other);
    assert_plain(&mut s, &answer, id_at(&answer, "id"));
    let task = drop_at(&mut s, "bpmn.task", 4.0, 6.0);
    for (from, to) in [(task, one), (one, task), (one, other)] {
        let answer = tool(&mut s, from, to);
        assert_plain(&mut s, &answer, id_at(&answer, "id"));
    }
}

#[test]
fn a_program_that_names_no_tool_gets_the_plain_connector() {
    let mut s = blank();
    let (from, to) = (drop_at(&mut s, "bpmn.task", 2.0, 4.0), drop_at(&mut s, "bpmn.task", 6.0, 4.0));
    for context in [json!(null), json!("flowchart")] {
        let answer = run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}, "page": 1, "context": context}));
        assert_plain(&mut s, &answer, id_at(&answer, "id"));
    }
}

#[test]
fn a_connector_on_empty_paper_of_a_new_bpmn_diagram_is_a_sequence_flow() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "bpmn_diagram"}));
    let answer = run(&mut s, "connector.add", json!({"from": {"x": 1, "y": 1}, "to": {"x": 3, "y": 1}, "page": 1, "context": "tool"}));
    assert_eq!((&answer["flow"], &answer["begin"], &answer["end"]), (&json!("sequence"), &json!(null), &json!(null)), "{answer}");
    let flow = id_at(&answer, "id");
    assert_eq!(in_graph(&mut s, flow)["kind"], json!("sequence_flow"));
}

#[test]
fn two_tasks_of_a_new_drawing_from_each_bpmn_template_are_joined_by_a_sequence_flow() {
    let finished = ["bpmn_purchase_request", "bpmn_employee_onboarding", "bpmn_help_desk_ticket", "bpmn_leave_request", "bpmn_customer_complaint"];
    for template in ["bpmn_diagram"].into_iter().chain(finished) {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"template": template, "units": "us"}));
        // Under every pool, where no template has a shape.
        let [from, to] = [3.0, 6.0].map(|x| drop_at(&mut s, "bpmn.task", x, 0.4));
        let answer = tool(&mut s, from, to);
        assert_eq!(answer["flow"], json!("sequence"), "{template}: {answer}");
        assert_eq!(said(&mut s, id_at(&answer, "id"))[0], json!("Sequence Flow"), "{template}");
    }
}

/// A lane is no element unless it is a lane of a pool.
#[test]
fn a_flowchart_with_lanes_keeps_its_plain_connector() {
    let mut s = blank();
    run(&mut s, "swimlane.create", json!({"lanes": 2}));
    let lanes = run(&mut s, "swimlane.info", json!({"page": 1}))["structures"][0]["lanes"].clone();
    let [from, to] = [0, 1].map(|at| {
        let process = drop_at(&mut s, "process", 4.0, 4.0);
        run(&mut s, "container.add_member", json!({"ids": [process], "container": id_at(&lanes[at], "id")}));
        process
    });
    let answer = tool(&mut s, from, to);
    assert_plain(&mut s, &answer, id_at(&answer, "id"));
}

/// For what a flow may leave. The end event is in `bpmn_refusals.rs`.
#[test]
fn one_loose_end_fits_the_kind_of_the_other() {
    let mut s = blank();
    let (task, data) = (drop_at(&mut s, "bpmn.task", 2.0, 4.0), drop_at(&mut s, "bpmn.data-object", 2.0, 2.0));
    for (from, kind) in [(task, "sequence"), (data, "association")] {
        let answer = run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"x": 6, "y": 4}, "page": 1, "context": "tool"}));
        assert_eq!((&answer["flow"], &answer["end"]), (&json!(kind), &json!(null)), "{answer}");
        let flow = id_at(&answer, "id");
        assert_eq!(said(&mut s, flow)[1], json!("One"));
    }
}

#[test]
fn each_way_of_autoconnect_draws_a_flow() {
    let mut s = blank();
    let (from, other) = (drop_at(&mut s, "bpmn.task", 3.0, 4.0), drop_at(&mut s, "bpmn.task", 7.0, 4.0));
    for (mut asked, label) in [
        (json!({"direction": "down"}), "AutoConnect"),
        (json!({"direction": "up", "master": "bpmn.gateway"}), "Drop On Page"),
        (json!({"direction": "right", "to": other}), "AutoConnect"),
        (json!({"direction": "right", "existing": true}), "AutoConnect"),
    ] {
        asked["from"] = json!(from);
        let steps = s.history().unwrap().undo_len();
        let answer = run(&mut s, "connector.autoconnect", asked.clone());
        assert_eq!((answer["flow"].as_str(), answer.get("notes")), (Some("sequence"), None), "{asked}: {answer}");
        assert_eq!((s.history().unwrap().undo_len(), s.history().unwrap().next_undo_label()), (steps + 1, Some(label)), "{asked}");
        let flow = id_at(&answer, "connector");
        assert_eq!(said(&mut s, flow)[0], json!("Sequence Flow"));
        assert_eq!(ticked(&mut s, flow), ["SequenceFlow"]);
    }
}

#[test]
fn autoconnect_says_an_association_and_leaves_a_plain_shape_a_plain_connector() {
    let mut s = blank();
    let task = drop_at(&mut s, "bpmn.task", 4.0, 4.0);
    let answer = run(&mut s, "connector.autoconnect", json!({"from": task, "direction": "up", "master": "bpmn.text-annotation"}));
    assert_eq!((&answer["flow"], &answer["notes"]), (&json!("association"), &json!([ASSOCIATION_WORDS])), "{answer}");
    let answer = run(&mut s, "connector.autoconnect", json!({"from": task, "direction": "down", "master": "rectangle"}));
    assert_plain(&mut s, &answer, id_at(&answer, "connector"));
}

/// The menu of a flow that no master made: its kinds with one tick, and a choice that the line, the rows and the tick follow. The two tasks are in two pools, which a message flow may join.
#[test]
fn the_kind_is_changed_from_the_menu() {
    let mut s = blank();
    let [from, to] = two_pools(&mut s).map(|lane| task_in(&mut s, lane, 4.0));
    let answer = tool(&mut s, from, to);
    let flow = id_at(&answer, "id");
    assert_eq!(ticked(&mut s, flow), ["MessageFlow"]);
    for (row, word, look_of_it) in [("Association", "Association", [3.0, 0.0, 3.0]), ("MessageFlow", "Message Flow", [2.0, 20.0, 16.0])] {
        let answer = run(&mut s, "shape.run_action", json!({"page": 1, "id": flow, "row": row}));
        assert_eq!((&answer["effect"], &answer["changed"]), (&json!("choose"), &json!(true)), "{answer}");
        assert_eq!(said(&mut s, flow)[0], json!(word));
        assert_eq!(look(&mut s, flow), look_of_it, "{row}");
        assert_eq!(ticked(&mut s, flow), [row]);
    }
}

/// The three kinds, each in the three formats: the look, the rows, the ticks and the kind that the page is read with, and a choice from the menu that the line of the opened drawing still follows.
#[test]
fn a_flow_is_the_same_in_a_file() {
    let mut s = blank();
    let lanes = two_pools(&mut s);
    let [from, to] = lanes.map(|lane| task_in(&mut s, lane, 4.0));
    let beside = task_in(&mut s, lanes[0], 6.0);
    let note = drop_at(&mut s, "bpmn.text-annotation", 8.0, 4.5);
    let flows = [(from, beside), (from, to), (beside, note)].map(|(from, to)| {
        let answer = tool(&mut s, from, to);
        id_at(&answer, "id")
    });
    let state = |s: &mut Session| flows.map(|flow| (look(s, flow), said(s, flow), ticked(s, flow), in_graph(s, flow)));
    let before = state(&mut s);
    assert_eq!(before.each_ref().map(|flow| flow.0[0]), [1.0, 2.0, 3.0], "a kind each");
    let dir = Dir::new();
    for name in ["flows.vsdx", "flows.diacraft", "flows.odg"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        assert_eq!(state(&mut again), before, "{name}");
        run(&mut again, "shape.run_action", json!({"page": 1, "id": flows[0], "row": "Association"}));
        assert_eq!(look(&mut again, flows[0]), [3.0, 0.0, 3.0], "{name}: the ends follow the kind");
    }
}

/// A flow is heard as its kind, by its alt text's description: the word follows a choice from the menu, and a description that a person gave stays.
#[test]
fn a_flow_is_described_by_its_kind() {
    let mut s = blank();
    let [upper, lower] = two_pools(&mut s);
    let [from, beside] = [3.0, 6.0].map(|x| task_in(&mut s, upper, x));
    let far = task_in(&mut s, lower, 4.0);
    // Each flow has the kinds that BPMN allows between its ends: no message flow stays inside a pool, and no sequence flow leaves one.
    for (to, kind, words) in [(beside, "SequenceFlow", "Sequence flow"), (far, "MessageFlow", "Message flow")] {
        let flow = id_at(&tool(&mut s, from, to), "id");
        let heard = |s: &mut Session| cell(s, flow, "User.visAltDescription");
        assert_eq!(heard(&mut s), json!(words), "{kind}: as it was drawn");
        for (row, words) in [("Association", "Association"), (kind, words)] {
            run(&mut s, "shape.run_action", json!({"page": 1, "id": flow, "row": row}));
            assert_eq!(heard(&mut s), json!(words), "{kind}: {row}");
        }
        run(&mut s, "shape.alt_text", json!({"page": 1, "id": flow, "description": "The order goes to the shop"}));
        run(&mut s, "shape.run_action", json!({"page": 1, "id": flow, "row": "Association"}));
        assert_eq!(heard(&mut s), json!("The order goes to the shop"), "{kind}");
    }
}
