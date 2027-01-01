//! The sequence flows and the message flows of a drawing in the file, and the connectors that it cannot hold.

use super::*;

const SEQUENCE: &str = "sequence-flow";
const MESSAGE: &str = "message-flow";

/// The id of the flow whose shape on the first page is `shape`.
fn flow_id(shape: u32) -> String {
    format!("flow_1_{shape}")
}

/// The id of the flow node called `name`.
fn node_id(out: &Out, name: &str) -> String {
    out.node(name).attr("id").unwrap().to_owned()
}

/// The ids that the flow node called `name` lists as its flows that come in, or go out.
fn listed(out: &Out, name: &str, way: &str) -> Vec<String> {
    out.node(name).children_named(way).map(|flow| flow.text().trim().to_owned()).collect()
}

/// Two pools, P with the steps T and V and Q with the step U. → the three steps and the frame of Q.
fn two_pools(d: &mut Drawing) -> ([u32; 3], u32) {
    let (_, desk) = d.pool(1, "P", 16.0);
    let (q, till) = d.pool(1, "Q", 6.0);
    ([d.put(1, desk, "task", "T"), d.put(1, desk, "task", "V"), d.put(1, till, "task", "U")], q)
}

/// The first default flow of a step is its default. Any other is a plain flow and is counted.
#[test]
fn v13_a_step_has_one_default_flow_and_each_flow_its_condition() {
    let mut d = Drawing::new();
    let [task, next] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let start = d.drop(1, "start-event", "S");
    let decides = d.drop(1, "gateway", "G");
    let mut flow = |text: &str, from: u32, condition: &str| {
        let flow = d.flow(1, SEQUENCE, text, [from, next]);
        d.set(1, flow, "BpmnConditionType", condition);
        flow
    };
    let (first, second) = (flow("first", task, "Default"), flow("second", task, "Default"));
    let (asks, begins) = (flow("asks", task, "Expression"), flow("begins", start, "Default"));
    let keeps = d.flow(1, SEQUENCE, "keeps", [decides, next]);
    d.keep(&json!({"page": 1, "id": keeps}), "bpmn_condition", "x > 1");
    let out = d.export();

    assert_eq!(out.node("T").attr("default"), Some(flow_id(first).as_str()));
    assert_eq!((out.node("S").attr("default"), out.node("G").attr("default")), (None, None));
    let condition = |flow: u32| out.with_id(&flow_id(flow)).child("conditionExpression").map(El::text);
    assert_eq!([first, second, begins].map(condition), [None, None, None]);
    assert_eq!([asks, keeps].map(condition), [Some(String::new()), Some("x > 1".to_owned())]);
    assert_eq!(["T", "S", "G"].map(|name| listed(&out, name, "outgoing").len()), [3, 1, 1]);
    assert_eq!(listed(&out, "U", "incoming"), [first, second, asks, begins, keeps].map(flow_id));
    assert_eq!(out.classes(), ["bpmn_write_default_dropped"]);
    out.assert_noted("bpmn_write_default_dropped", 2, &["second", "begins"]);
}

/// A gateway that chooses by conditions has a default flow, and one that does not has none.
#[test]
fn a_gateway_that_chooses_has_a_default_flow() {
    for (kind, has_one) in [("Exclusive", true), ("Inclusive", true), ("Complex", true), ("Parallel", false), ("Parallel Event (Instantiate)", false)]
    {
        let mut d = Drawing::new();
        let (decides, next) = (d.drop(1, "gateway", "G"), d.drop(1, "task", "T"));
        d.say(1, decides, "BpmnGatewayType", kind);
        // An event-based gateway leads to no other task.
        d.say(1, next, "BpmnTaskType", "Receive");
        let flow = d.flow(1, SEQUENCE, "else", [decides, next]);
        d.set(1, flow, "BpmnConditionType", "Default");
        let out = d.export();
        let id = flow_id(flow);
        assert_eq!(out.node("G").attr("default"), has_one.then_some(id.as_str()), "{kind}");
        assert_eq!(out.noted("bpmn_write_default_dropped").0, u64::from(!has_one), "{kind}");
    }
}

/// A default flow keeps the condition of an opened file with its language. A flow without a condition keeps it only behind a gateway, for elsewhere a person took it away.
#[test]
fn a_kept_condition_is_written_where_the_flow_still_has_it() {
    for (master, row, is_kept) in [("gateway", "None", true), ("task", "None", false), ("task", "Default", true), ("task", "Expression", true)] {
        let mut d = Drawing::new();
        let (from, to) = (d.drop(1, master, "A"), d.drop(1, "task", "B"));
        let flow = d.flow(1, SEQUENCE, "", [from, to]);
        d.set(1, flow, "BpmnConditionType", row);
        for (name, value) in [("bpmn_condition", "a < 2"), ("bpmn_condition_language", "urn:feel")] {
            d.keep(&json!({"page": 1, "id": flow}), name, value);
        }
        let out = d.export();
        let said = out.with_id(&flow_id(flow)).child("conditionExpression").map(|said| (said.text(), said.attr("language").map(str::to_owned)));
        assert_eq!(said, is_kept.then(|| ("a < 2".to_owned(), Some("urn:feel".to_owned()))), "{master} {row}");
    }
}

/// What the file cannot hold is left out, and what BPMN forbids is written. Each is counted.
#[test]
fn v18_a_flow_that_bpmn_forbids_is_written_and_one_without_an_end_is_not() {
    let mut d = Drawing::new();
    let ([t, v, u], _) = two_pools(&mut d);
    let data = d.drop(1, "data-object", "D");
    let decides = d.drop(1, "gateway", "G");
    d.line(1, SEQUENCE, "loose", [json!({"id": t}), Value::Null]);
    d.forbidden(1, SEQUENCE, "", [t, data]);
    d.forbidden(1, MESSAGE, "from a gateway", [decides, u]);
    let over = d.forbidden(1, SEQUENCE, "over", [t, u]);
    let within = d.forbidden(1, MESSAGE, "within", [t, v]);
    let out = d.export();

    out.assert_noted("bpmn_write_flows_left_out", 3, &["loose", "T to D", "from a gateway"]);
    out.assert_noted("bpmn_write_flows_forbidden", 2, &["over", "within"]);
    assert_eq!(out.classes().len(), 2);
    assert_eq!(out.all("sequenceFlow").len(), 1);
    assert_eq!(ends(out.with_id(&flow_id(over))), [node_id(&out, "T"), node_id(&out, "U")]);
    assert_eq!(out.holder(&flow_id(over)).attr("id"), out.holder(&node_id(&out, "T")).attr("id"), "it stands in the process of its source");
    assert_eq!(out.all("messageFlow").len(), 1);
    assert_eq!((name(out.with_id(&flow_id(within))), out.holder(&flow_id(within)).local()), ("within".to_owned(), "collaboration"));
}

/// A flow from a step to itself is one flow that comes in and goes out.
#[test]
fn e12_a_flow_from_a_step_to_itself_comes_in_and_goes_out() {
    let mut d = Drawing::new();
    let task = d.drop(1, "task", "T");
    let again = d.flow(1, SEQUENCE, "again", [task, task]);
    let out = d.export();
    let id = node_id(&out, "T");
    assert_eq!(ends(out.with_id(&flow_id(again))), [id.clone(), id]);
    assert_eq!((listed(&out, "T", "incoming"), listed(&out, "T", "outgoing")), (vec![flow_id(again)], vec![flow_id(again)]));
    assert_eq!(out.classes(), [""; 0]);
}

#[test]
fn two_flows_between_the_same_steps_are_two_flows() {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let flows = ["one", "two"].map(|text| d.flow(1, SEQUENCE, text, [t, u]));
    let out = d.export();
    assert_eq!(out.all("sequenceFlow").into_iter().map(name).collect::<Vec<_>>(), ["one", "two"]);
    assert_eq!(listed(&out, "U", "incoming"), flows.map(flow_id));
    assert_eq!(out.answer["flows"], 2);
}

/// A flow stands in the innermost sub-process that holds both of its ends.
#[test]
fn a_flow_stands_in_the_innermost_sub_process_that_holds_both_ends() {
    let mut d = Drawing::new();
    let outer = d.drop_at(1, "expanded-sub-process", "Outer", [5.0, 30.0]);
    let mut put = |container: u32, master: &str, name: &str, at: [f64; 2]| {
        let id = d.drop_at(1, master, name, at);
        run(&mut d.s, "container.add_member", json!({"page": 1, "ids": [id], "container": container}));
        id
    };
    let inner = put(outer, "expanded-sub-process", "Inner", [5.0, 30.0]);
    let deep = [put(inner, "task", "A", [4.0, 30.0]), put(inner, "task", "B", [6.0, 30.0])];
    let middle = put(outer, "task", "C", [5.0, 40.0]);
    let outside = d.drop_at(1, "task", "D", [5.0, 70.0]);
    let within = d.flow(1, SEQUENCE, "", deep);
    let up = d.forbidden(1, SEQUENCE, "", [deep[0], middle]);
    let out_of_all = d.forbidden(1, SEQUENCE, "", [deep[1], outside]);
    let out = d.export();
    let held_by = |flow: u32| name(out.holder(&flow_id(flow)));
    assert_eq!([within, up, out_of_all].map(held_by), ["Inner", "Outer", "Page-1"]);
    out.assert_noted("bpmn_write_flows_forbidden", 2, &["A to C", "B to D"]);
}

/// A message flow ends on a pool by its frame or by a lane of it, with nothing in the pool too.
#[test]
fn a_message_flow_leaves_a_black_box_and_reaches_a_pool_by_its_lane() {
    let mut d = Drawing::new();
    let (_, desk) = d.pool(1, "P", 16.0);
    let task = d.put(1, desk, "task", "T");
    let (q, till) = d.pool(1, "Q", 6.0);
    let asks = d.line(1, MESSAGE, "asks", [json!({"id": q, "point": 0}), json!({"id": task})]);
    let answers = d.line(1, MESSAGE, "answers", [json!({"id": task}), Value::Null]);
    d.by_hand(|doc| glue(doc, 1, (answers, "EndX"), (till, "PinX")));
    let out = d.export();
    let (pool, step) = (format!("pool_1_{q}"), node_id(&out, "T"));
    assert_eq!(ends(out.with_id(&flow_id(asks))), [pool.clone(), step.clone()]);
    assert_eq!(ends(out.with_id(&flow_id(answers))), [step, pool]);
    assert_eq!(out.classes(), [""; 0]);
}

/// A message flow makes a collaboration though the page has no pool.
#[test]
fn a_message_flow_without_a_pool_stands_in_a_collaboration() {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let flow = d.forbidden(1, MESSAGE, "", [t, u]);
    let out = d.export();
    assert_eq!(out.planes(), [("Page-1".to_owned(), "collaboration_1".to_owned())]);
    assert_eq!((out.holder(&flow_id(flow)).local(), out.all("participant").len()), ("collaboration", 0));
    assert_eq!(out.processes(), ["process Page-1 [task T, task U]"]);
    out.assert_noted("bpmn_write_flows_forbidden", 1, &["T to U"]);
}

/// A plain line is the flow that a new connector between the same two elements would be.
#[test]
fn a_plain_line_between_two_elements_is_the_flow_that_bpmn_allows() {
    let mut d = Drawing::new();
    let ([t, v, u], _) = two_pools(&mut d);
    let data = d.drop(1, "data-object", "D");
    let lines = [d.plain_line(1, t, v), d.plain_line(1, t, u), d.plain_line(1, data, v), d.plain_line(1, data, t)];
    d.write(1, lines[3], "seen");
    let out = d.export();
    let made: Vec<&str> = lines.iter().map(|line| out.with_id(&flow_id(*line)).local()).collect();
    assert_eq!(made, ["sequenceFlow", "messageFlow", "dataInputAssociation", "dataInputAssociation"]);
    out.assert_noted("bpmn_write_lines_as_flows", 4, &["T to V", "T to U", "D to V", "seen"]);
    assert_eq!(out.classes().len(), 1, "a line that is a flow is no shape that was left out");
}

/// A line from a start event to an end event of another pool is no flow that BPMN has, so it is a shape like any.
#[test]
fn e14_a_plain_line_that_no_flow_can_be_is_a_shape_left_out() {
    let mut d = Drawing::new();
    let (_, desk) = d.pool(1, "P", 16.0);
    let (_, till) = d.pool(1, "Q", 6.0);
    let (start, end) = (d.put(1, desk, "start-event", "S"), d.put(1, till, "end-event", "E"));
    let line = d.plain_line(1, start, end);
    d.write(1, line, "far");
    let out = d.export();
    assert_eq!(out.classes(), ["bpmn_write_shapes_left_out"]);
    out.assert_noted("bpmn_write_shapes_left_out", 1, &["far"]);
}

/// A flow that is glued to a shape inside an element has the element as its end.
#[test]
fn a_flow_glued_to_a_member_of_an_element_ends_on_the_element() {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let flow = d.line(1, SEQUENCE, "", [Value::Null, json!({"id": u})]);
    let mark = 9_000;
    d.by_hand(|doc| {
        // Before the member that holds the name, which typing goes to and which stays the last.
        let task = shape_of(doc, 1, t);
        let mut members: Vec<_> = task.children.iter().cloned().collect();
        members.insert(0, Arc::new(Shape::new(mark)));
        task.children = ShapeList::from_vec(members);
        glue(doc, 1, (flow, "BeginX"), (mark, "PinX"));
    });
    let out = d.export();
    assert_eq!(ends(out.with_id(&flow_id(flow))), ["T", "U"].map(|name| node_id(&out, name)));
}

/// A hidden flow is a hidden shape, and a flow to a hidden step has an end that is not in the file.
#[test]
fn a_hidden_flow_and_a_flow_to_a_hidden_step_are_left_out() {
    let mut d = Drawing::new();
    let [t, u, gone] = ["T", "U", "Gone"].map(|name| d.drop(1, "task", name));
    let hidden = d.flow(1, SEQUENCE, "unseen", [t, u]);
    d.flow(1, SEQUENCE, "", [t, gone]);
    d.hide(1, &[hidden, gone]);
    let out = d.export();
    assert!(out.all("sequenceFlow").is_empty());
    out.assert_noted("bpmn_write_hidden_left_out", 2, &["Gone", "unseen"]);
    out.assert_noted("bpmn_write_flows_left_out", 1, &["T to Gone"]);
}

/// The file opened again has each flow between the same steps, with its text and its condition.
#[test]
fn each_flow_comes_back_with_its_ends_its_text_and_its_condition() {
    let mut d = Drawing::new();
    let ([t, v, u], _) = two_pools(&mut d);
    let yes = d.flow(1, SEQUENCE, "Yes", [t, v]);
    d.set(1, yes, "BpmnConditionType", "Expression");
    d.flow(1, SEQUENCE, "", [v, v]);
    d.flow(1, MESSAGE, "Order", [t, u]);
    let flows = |d: &mut Drawing| -> Vec<String> {
        let graph = run(&mut d.s, "bpmn.graph", json!({"page": 1}));
        let named =
            |id: &Value| graph["elements"].as_array().unwrap().iter().find(|element| element["shape"] == *id).map(|element| element["name"].clone());
        let told = |flow: &Value| json!([flow["kind"], flow["name"], named(&flow["from"]), named(&flow["to"]), flow["condition"]]);
        let mut flows: Vec<String> = graph["flows"].as_array().unwrap().iter().map(|flow| told(flow).to_string()).collect();
        flows.sort();
        flows
    };
    let before = flows(&mut d);
    assert_eq!(before.len(), 3);
    let out = d.export();
    assert_eq!(flows(&mut out.opened()), before);
}
