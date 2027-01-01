//! What process a BPMN page holds, asked by the command `bpmn.graph`: of a drawing made by hand, of the same drawing saved and opened again, and of pages at the limits.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::run;
use crate::support::glue_target::on_shape;
use crate::support::native_common::Dir;

pub(super) fn id_at(told: &Value, key: &str) -> u64 {
    told[key].as_u64().unwrap_or_else(|| panic!("no {key} in {told}"))
}

pub(crate) fn drop_at(s: &mut Session, master: &str, name: &str, x: f64, y: f64) -> u64 {
    let id = id_at(&run(s, "shape.drop", json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": 1, "x": x, "y": y})), "id");
    if !name.is_empty() {
        run(s, "shape.set_text", json!({"id": id, "text": name}));
    }
    id
}

/// Drops the flow and glues its two ends, also where BPMN forbids it: a file may hold such a flow.
pub(crate) fn join(s: &mut Session, master: &str, name: &str, from: u64, to: u64) -> u64 {
    let flow = drop_at(s, master, "", 1.0, 1.0);
    for (end, id) in [("begin", from), ("end", to)] {
        let target = on_shape(s, 1, u32::try_from(id).unwrap());
        run(s, "connector.reconnect", json!({"id": flow, "end": end, "target": target, "bpmn_check": false}));
    }
    if !name.is_empty() {
        run(s, "shape.set_text", json!({"id": flow, "text": name}));
    }
    flow
}

pub(crate) fn put_in(s: &mut Session, id: u64, container: u64) {
    run(s, "container.add_member", json!({"ids": [id], "container": container}));
}

/// The names of the shapes `ids` of an answer's `elements`.
fn names(graph: &Value, ids: &Value) -> Vec<String> {
    ids.as_array().unwrap().iter().map(|id| of(graph, id.as_u64().unwrap())["name"].as_str().unwrap().to_owned()).collect()
}

/// The element or the flow `id` of an answer.
fn of(graph: &Value, id: u64) -> &Value {
    let mut all = ["elements", "flows"].into_iter().flat_map(|key| graph[key].as_array().unwrap());
    all.find(|told| told["shape"] == id).unwrap_or_else(|| panic!("{id} is not in {graph}"))
}

/// The page: an order that a clerk enters and a boss approves.
pub(crate) fn approval() -> (Session, [u64; 3]) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let pool = drop_at(&mut s, "pool", "", 5.0, 5.0);
    let lanes = |s: &mut Session| -> Vec<u64> {
        let told = run(s, "swimlane.info", json!({"page": 1}));
        told["structures"][0]["lanes"].as_array().unwrap().iter().map(|lane| id_at(lane, "id")).collect()
    };
    let first = lanes(&mut s)[0];
    run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"}));
    let [clerk, boss] = lanes(&mut s)[..] else { panic!("two lanes") };
    run(&mut s, "shape.set_text", json!({"id": clerk, "text": "Clerk"}));
    run(&mut s, "shape.set_text", json!({"id": boss, "text": "Boss"}));
    let steps = [
        ("start-event", "Start", clerk),
        ("task", "Enter", clerk),
        ("gateway", "OK?", boss),
        ("task", "Pay", clerk),
        ("end-event", "End", clerk),
        ("end-event", "Rejected", boss),
    ];
    let made = steps.map(|(master, name, lane)| {
        let id = drop_at(&mut s, master, name, 5.0, 5.0);
        put_in(&mut s, id, lane);
        id
    });
    let [start, enter, ok, pay, end, rejected] = made;
    for (name, from, to) in [("", start, enter), ("", enter, ok), ("Yes", ok, pay), ("No", ok, rejected), ("", pay, end)] {
        join(&mut s, "sequence-flow", name, from, to);
    }
    (s, [pool, clerk, boss])
}

#[test]
fn the_page_of_an_approval_is_told_in_the_order_it_flows_with_the_lane_of_each_step() {
    let (mut s, [pool, clerk, boss]) = approval();
    let graph = run(&mut s, "bpmn.graph", json!({"page": 1}));
    assert_eq!(names(&graph, &graph["order"]), ["Start", "Enter", "OK?", "Pay", "End", "Rejected"]);
    let lanes: Vec<u64> = graph["order"].as_array().unwrap().iter().map(|id| id_at(of(&graph, id.as_u64().unwrap()), "lane")).collect();
    assert_eq!(lanes, [clerk, clerk, boss, clerk, clerk, boss]);
    assert_eq!(graph["pools"].as_array().unwrap().len(), 1);
    assert_eq!((id_at(&graph["pools"][0], "shape"), &graph["pools"][0]["lanes"]), (pool, &json!([clerk, boss])));
    let labels: Vec<&str> = graph["flows"].as_array().unwrap().iter().map(|flow| flow["name"].as_str().unwrap()).collect();
    assert_eq!(labels, ["", "", "Yes", "No", ""]);
    assert_eq!((&graph["plain_lines"], &graph["page"]), (&json!(0), &json!(1)));
}

/// A page with something of each figure: kinds that are not the usual ones, an event on an edge, a member of a group, ends that reach no element and a plain line.
fn of_each_figure(s: &mut Session) {
    let outer = drop_at(s, "expanded-sub-process", "Handle", 5.0, 5.0);
    let inside = drop_at(s, "task", "Look", 5.0, 5.0);
    put_in(s, inside, outer);
    let timer = drop_at(s, "intermediate-event", "Late", 5.0, 5.0);
    run(s, "container.attach_edge", json!({"id": timer, "container": outer, "edge": "bottom"}));
    let call = drop_at(s, "call-activity", "Bill", 9.0, 5.0);
    run(s, "page.add", json!({"name": "Billing"}));
    run(s, "hyperlink.add", json!({"page": 1, "ids": [call], "links": [{"sub_address": "Billing"}]}));
    run(s, "hyperlink.add", json!({"page": 1, "ids": [outer], "links": [{"address": "handling.vsdx"}]}));
    let service = drop_at(s, "task", "Send", 9.0, 7.0);
    let decides = drop_at(s, "gateway", "", 9.0, 9.0);
    let (paper, store) = (drop_at(s, "data-object", "Order", 1.0, 9.0), drop_at(s, "data-store", "Orders", 1.0, 7.0));
    let members = [drop_at(s, "task", "One", 1.0, 3.0), drop_at(s, "task", "Two", 2.5, 3.0)];
    run(s, "shape.group", json!({"ids": members}));
    let plain = id_at(&run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 12.0, "y": 3.0})), "id");
    for (id, row, value) in [
        (timer, "BpmnTriggerOrResult", json!("Timer")),
        (timer, "BpmnEventType", json!("Intermediate (Non-Interrupting)")),
        (service, "BpmnTaskType", json!("Service")),
        (service, "BpmnLoopType", json!("Parallel MultiInstance")),
        (decides, "BpmnMarkerVisible", json!(true)),
    ] {
        run(s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
    }
    let yes = join(s, "sequence-flow", "Big", decides, call);
    run(s, "shapedata.set", json!({"id": yes, "row": "BpmnConditionType", "value": "Expression"}));
    join(s, "sequence-flow", "", timer, service);
    join(s, "association", "", paper, inside);
    join(s, "data-association", "", inside, store);
    join(s, "message-flow", "", outer, plain);
    drop_at(s, "sequence-flow", "", 12.0, 9.0);
    run(s, "connector.add", json!({"from": {"id": call}, "to": {"id": service}}));
}

#[test]
fn each_figure_is_told_in_a_word_of_its_own_with_what_is_unusual_beside_it() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    of_each_figure(&mut s);
    let graph = run(&mut s, "bpmn.graph", json!({}));
    let named = |name: &str| {
        let mut told =
            graph["elements"].as_array().unwrap().iter().find(|element| element["name"] == name).unwrap_or_else(|| panic!("{name}: {graph}")).clone();
        told.as_object_mut().unwrap().remove("name");
        told
    };
    let shape = |name: &str| named(name)["shape"].clone();
    let nowhere = json!({"pool": null, "lane": null, "scope": null, "attached_to": null, "subprocess": null});
    let with = |mut told: Value, more: Value| {
        told.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        told
    };
    let free = |name: &str, kind: &str| with(nowhere.clone(), json!({"shape": shape(name), "kind": kind}));
    assert_eq!(named("Handle"), with(free("Handle", "sub_process"), json!({"expanded": true, "subprocess_state": "document"})));
    assert_eq!(named("Look"), with(free("Look", "task"), json!({"scope": shape("Handle")})));
    let on_edge =
        json!({"scope": shape("Handle"), "attached_to": shape("Handle"), "event_type": "Intermediate (Non-Interrupting)", "trigger": "Timer"});
    assert_eq!(named("Late"), with(free("Late", "intermediate_event"), on_edge));
    let billing = s.document().unwrap().numbered_pages().find(|page| &*page.name == "Billing").unwrap().id;
    assert_eq!(named("Bill"), with(free("Bill", "call_activity"), json!({"subprocess": billing})));
    assert_eq!(named("Send"), with(free("Send", "task"), json!({"task_type": "Service", "loop": "Parallel MultiInstance"})));
    assert_eq!(named(""), with(free("", "exclusive_gateway"), json!({"marker": true})));
    assert_eq!(named("One"), with(free("One", "task"), json!({"member": true})));
    assert_eq!((named("Order"), named("Orders")), (free("Order", "data_object"), free("Orders", "data_store")));
    let without_shape = |mut flow: Value| {
        flow.as_object_mut().unwrap().remove("shape");
        flow
    };
    let flows: Vec<Value> = graph["flows"].as_array().unwrap().iter().cloned().map(without_shape).collect();
    let plain = flows[4]["to"].clone();
    assert!(
        plain.is_u64() && !graph["elements"].as_array().unwrap().iter().any(|element| element["shape"] == plain),
        "a plain shape is named and is no element"
    );
    let flow = |kind: &str, name: &str, from: Value, to: Value, condition: Value| json!({"kind": kind, "name": name, "from": from, "to": to, "condition": condition});
    assert_eq!(
        flows,
        [
            flow("sequence_flow", "Big", shape(""), shape("Bill"), json!("Expression")),
            flow("sequence_flow", "", shape("Late"), shape("Send"), json!("None")),
            flow("association", "", shape("Order"), shape("Look"), json!(null)),
            with(flow("association", "", shape("Look"), shape("Orders"), json!(null)), json!({"direction": "One"})),
            flow("message_flow", "", shape("Handle"), plain, json!(null)),
            flow("sequence_flow", "", json!(null), json!(null), json!("None")),
        ]
    );
    assert_eq!(graph["plain_lines"], 1);
}

#[test]
fn a_page_saved_and_opened_again_in_each_format_gives_the_same_answer() {
    let dir = Dir::new();
    let mut second = Session::isolated();
    run(&mut second, "file.new", json!({}));
    of_each_figure(&mut second);
    for (what, mut s) in [("approval", approval().0), ("figures", second)] {
        let before = run(&mut s, "bpmn.graph", json!({}));
        assert!(before["elements"].as_array().unwrap().len() > 6, "{before}");
        for extension in ["vsdx", "odg", "diacraft"] {
            let path = dir.path(&format!("{what}.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut opened = Session::isolated();
            run(&mut opened, "file.open", json!({"path": path}));
            assert_eq!(run(&mut opened, "bpmn.graph", json!({})), before, "{what} as .{extension}");
        }
    }
}

#[test]
fn a_page_with_no_bpmn_elements_gives_empty_lists_and_a_page_that_is_not_there_is_refused() {
    let mut s = Session::isolated();
    assert!(s.execute("bpmn.graph", &json!({})).is_err(), "no drawing is open");
    run(&mut s, "file.new", json!({}));
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 3.0}));
    let empty = json!({"page": 1, "elements": [], "flows": [], "pools": [], "order": [], "plain_lines": 0});
    assert_eq!(run(&mut s, "bpmn.graph", json!({})), empty);
    let refused = s.execute("bpmn.graph", &json!({"page": 9})).unwrap_err().to_string();
    assert!(refused.contains("there is no page 9"), "{refused}");
}

/// Change Shape makes one element of another. The new one is of the type that its figure shows, whatever data it takes along: a page tells it, and a BPMN file has it.
#[test]
fn an_element_changed_to_another_is_the_one_that_its_figure_shows() {
    let figures = [
        ("end-event", "end_event"),
        ("task", "task"),
        ("gateway", "exclusive_gateway"),
        ("data-object", "data_object"),
        ("text-annotation", "text_annotation"),
    ];
    for (from, _) in figures {
        for (to, kind) in figures.into_iter().filter(|(to, _)| *to != from) {
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({}));
            let id = drop_at(&mut s, from, "Pay", 3.0, 3.0);
            let changed = run(&mut s, "shape.change", json!({"ids": [id], "master": format!("bpmn.{to}")}));
            let graph = run(&mut s, "bpmn.graph", json!({}));
            let told = of(&graph, changed["changed"][0].as_u64().unwrap());
            assert_eq!((&told["kind"], &told["name"]), (&json!(kind), &json!("Pay")), "{from} to {to}: {told}");
            let dir = Dir::new();
            assert_eq!(run(&mut s, "file.export", json!({"path": dir.path("a.bpmn")}))["elements"], 1, "{from} to {to}");
        }
    }
}

/// The frame of a pool has its categories itself, with its lanes or without them. It is a pool still when Change Shape gives it another figure, and a BPMN file has it.
#[test]
fn a_pool_changed_to_another_figure_is_a_pool_still() {
    for (to, has_lanes) in [("task", true), ("task", false), ("end-event", false), ("gateway", false)] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        let pool = drop_at(&mut s, "pool", "", 5.0, 4.0);
        let graph = run(&mut s, "bpmn.graph", json!({}));
        if !has_lanes {
            let lanes: Vec<&Value> = graph["elements"].as_array().unwrap().iter().filter(|el| el["kind"] == "lane").map(|el| &el["shape"]).collect();
            assert_eq!(lanes.len(), 1, "{graph}");
            run(&mut s, "shape.delete", json!({"ids": lanes}));
        }
        let changed = run(&mut s, "shape.change", json!({"ids": [pool], "master": format!("bpmn.{to}")}));
        let graph = run(&mut s, "bpmn.graph", json!({}));
        assert_eq!(of(&graph, changed["changed"][0].as_u64().unwrap())["kind"], "pool", "{to}: {graph}");
        let dir = Dir::new();
        run(&mut s, "file.export", json!({"path": dir.path("a.bpmn")}));
    }
}

/// A file with `count` tasks that have no master.
pub(crate) fn tasks(count: u32) -> Vec<u8> {
    let rows = r#"<Section N="User"><Row N="msvShapeCategories"><Cell N="Value" V="Task" U="STR"/></Row></Section><Section N="Property"><Row N="BpmnElementType"><Cell N="Value" V="Sub-Process" U="STR"/></Row></Section>"#;
    let shapes: String = (1..=count).map(|id| shape(id, rows)).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes)).build()
}

#[test]
fn a_page_of_5_000_elements_is_told_and_one_of_5_001_is_refused_in_words() {
    let dir = Dir::new();
    let opened = |count: u32| {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": dir.write(&format!("{count}.vsdx"), &tasks(count))}));
        s.execute("bpmn.graph", &json!({}))
    };
    let told = opened(5_000).unwrap();
    assert_eq!((told["elements"].as_array().unwrap().len(), told["order"].as_array().unwrap().len()), (5_000, 5_000));
    let refused = opened(5_001).unwrap_err().to_string();
    assert!(refused.contains("This page has more than 5,000 BPMN elements."), "{refused}");
}

/// Two tasks and the flow between them, made into a master of one's own and dropped beside a loose task: the .bpmn file holds all, and leaves nothing out.
#[test]
fn a_bpmn_file_holds_the_shapes_of_a_master_of_ones_own_and_their_flow() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let (ask, pay) = (drop_at(&mut s, "task", "Ask", 2.0, 5.0), drop_at(&mut s, "task", "Pay", 5.0, 5.0));
    let shapes = [ask, pay, join(&mut s, "sequence-flow", "", ask, pay)];
    let made = run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": shapes, "name": "Ask and pay"}));
    run(&mut s, "shape.delete", json!({"ids": shapes}));
    run(&mut s, "shape.drop", json!({"master": made["id"], "stencil": "document", "page": 1, "x": 5.0, "y": 5.0}));
    drop_at(&mut s, "task", "Loose", 5.0, 9.0);
    let dir = Dir::new();
    let path = dir.path("own.bpmn");
    let saved = run(&mut s, "file.save_as", json!({"path": path}));
    assert_eq!((&saved["elements"], &saved["flows"]), (&json!(3), &json!(1)), "{saved}");
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": path}));
    let graph = run(&mut opened, "bpmn.graph", json!({}));
    let mut told: Vec<&str> = graph["elements"].as_array().unwrap().iter().map(|element| element["name"].as_str().unwrap()).collect();
    told.sort_unstable();
    assert_eq!(told, ["Ask", "Loose", "Pay"]);
    let [flow] = &graph["flows"].as_array().unwrap()[..] else { panic!("one flow: {graph}") };
    assert_eq!(flow["kind"], "sequence_flow");
    assert_eq!(names(&graph, &json!([flow["from"], flow["to"]])), ["Ask", "Pay"]);
}
