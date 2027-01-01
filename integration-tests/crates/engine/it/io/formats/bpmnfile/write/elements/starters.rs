//! The finished BPMN processes that a person starts from, written and opened again.

use super::*;

const STARTERS: [&str; 5] =
    ["bpmn_purchase_request", "bpmn_employee_onboarding", "bpmn_help_desk_ticket", "bpmn_leave_request", "bpmn_customer_complaint"];

/// What the command says of an element that is no flow node.
const BESIDE: [&str; 7] = ["pool", "lane", "data_object", "data_store", "message", "text_annotation", "group"];

/// The flow nodes of the first page, each with its kind, its name, and the names of its pool and its lane, in the order of these.
fn nodes(d: &mut Drawing) -> Vec<[String; 6]> {
    let page = d.doc().first_foreground_page().unwrap().id;
    let graph = run(&mut d.s, "bpmn.graph", json!({"page": page}));
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let structures = run(&mut d.s, "swimlane.info", json!({"page": page}));
    let lanes: Vec<&Value> = structures["structures"].as_array().unwrap().iter().flat_map(|pool| pool["lanes"].as_array().unwrap()).collect();
    let lane = |id: &Value| lanes.iter().find(|lane| lane["id"] == *id).map(|lane| text(&lane["text"])).unwrap_or_default();
    let pools = graph["pools"].as_array().unwrap();
    let pool = |id: &Value| pools.iter().find(|pool| pool["shape"] == *id).map(|pool| text(&pool["name"])).unwrap_or_default();
    let elements = graph["elements"].as_array().unwrap().iter().filter(|element| !BESIDE.contains(&element["kind"].as_str().unwrap()));
    let mut nodes: Vec<[String; 6]> = elements
        .map(|element| {
            let [kind, name, task, trigger] = ["kind", "name", "task_type", "trigger"].map(|key| text(&element[key]));
            [kind, name, task, trigger, pool(&element["pool"]), lane(&element["lane"])]
        })
        .collect();
    nodes.sort();
    nodes
}

/// The pools of the first page with the names of their lanes, from the top of the page.
fn pools(d: &mut Drawing) -> Vec<(String, Vec<String>)> {
    let page = d.doc().first_foreground_page().unwrap().id;
    let graph = run(&mut d.s, "bpmn.graph", json!({"page": page}));
    let told = run(&mut d.s, "swimlane.info", json!({"page": page}));
    let mut pools = Vec::new();
    for pool in graph["pools"].as_array().unwrap() {
        let structure = told["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == pool["shape"]).unwrap();
        let lanes = structure["lanes"].as_array().unwrap().iter().map(|lane| lane["text"].as_str().unwrap_or_default().to_owned());
        pools.push((pool["name"].as_str().unwrap().to_owned(), lanes.collect()));
    }
    pools
}

/// The flows of the first page, each with its kind, its name, the names of its ends, its condition and its direction, in the order of these.
fn flows(d: &mut Drawing) -> Vec<[String; 6]> {
    let page = d.doc().first_foreground_page().unwrap().id;
    let graph = run(&mut d.s, "bpmn.graph", json!({"page": page}));
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let elements = graph["elements"].as_array().unwrap();
    let end = |id: &Value| {
        elements.iter().find(|element| element["shape"] == *id).map(|element| text(&element["name"])).expect("each end is on an element")
    };
    let mut flows: Vec<[String; 6]> = graph["flows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|flow| {
            let [kind, name, condition, direction] = ["kind", "name", "condition", "direction"].map(|key| text(&flow[key]));
            [kind, name, end(&flow["from"]), end(&flow["to"]), condition, direction]
        })
        .collect();
    flows.sort();
    flows
}

/// The sequence flows and the message flows of the file, each with its kind, its name and the names of its ends, in the order of these.
fn written_flows(out: &Out) -> Vec<[String; 4]> {
    let mut flows = Vec::new();
    for (local, kind) in [("sequenceFlow", "sequence_flow"), ("messageFlow", "message_flow")] {
        for flow in out.all(local) {
            let [from, to] = ends(flow).map(|end| name(out.with_id(&end)));
            flows.push([kind.to_owned(), name(flow), from, to]);
        }
    }
    flows.sort();
    flows
}

/// Every flow of a starter is in the file with its ends, and is one again when the file is opened.
#[test]
fn each_starter_has_every_flow_in_the_file_with_its_ends() {
    for id in STARTERS {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"template": id, "units": "us"}));
        let mut d = Drawing { s, beside: 0 };
        let out = d.export();
        let wanted = flows(&mut d);
        assert!(wanted.len() > 5, "{id}: {wanted:?}");
        let mut joined: Vec<[String; 4]> = wanted
            .iter()
            .filter(|flow| flow[0] != "association")
            .map(|[kind, name, from, to, ..]| [kind, name, from, to].map(Clone::clone))
            .collect();
        joined.sort();
        assert_eq!(written_flows(&out), joined, "{id}");
        let associations: usize = ["association", "dataInputAssociation", "dataOutputAssociation"].map(|local| out.all(local).len()).iter().sum();
        assert_eq!(associations, wanted.len() - joined.len(), "{id}");
        for class in ["bpmn_write_flows_left_out", "bpmn_write_lines_as_flows", "bpmn_write_flows_forbidden", "bpmn_write_default_dropped"] {
            assert_eq!(out.noted(class).0, 0, "{id}: {class}");
        }
        assert_eq!(flows(&mut out.opened()), wanted, "{id}");
    }
}

#[test]
fn each_starter_opened_again_has_its_steps_in_their_pools_and_lanes() {
    for id in STARTERS {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"template": id, "units": "us"}));
        let mut d = Drawing { s, beside: 0 };
        let out = d.export();
        let wanted = nodes(&mut d);
        assert!(wanted.len() > 5, "{id}: {wanted:?}");
        let written = out.all("process").into_iter().flat_map(everything).filter(|el| NODES.contains(&el.local())).count();
        assert_eq!(written, wanted.len(), "{id}: each step is in the file once");
        for class in ["bpmn_write_hidden_left_out", "bpmn_write_kind_changed", "bpmn_write_pool_in_subprocess", "bpmn_write_lane_left_out"] {
            assert_eq!(out.noted(class).0, 0, "{id}: {class}");
        }
        let mut again = out.opened();
        assert_eq!(nodes(&mut again), wanted, "{id}");
        assert_eq!(pools(&mut again), pools(&mut d), "{id}");
    }
}
