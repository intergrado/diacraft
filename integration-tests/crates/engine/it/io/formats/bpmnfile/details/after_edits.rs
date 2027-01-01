//! What becomes of the details when the drawing changes, and what Undo gives back.

use super::*;

/// Opens `file` and saves it, runs the commands that `steps` makes of the drawing, saves again, then undoes each command and saves a third time. The third save has the elements and the
/// diagrams of the first. → the file and the answer of the second.
#[track_caller]
pub(super) fn changed(file: &str, steps: impl Fn(&Document) -> Vec<(&'static str, Json)>) -> (String, Json) {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, file);
    let (plain, _) = save(&mut s, &dir, "plain.bpmn");
    let steps = steps(doc(&s));
    for (id, params) in &steps {
        run(&mut s, id, params.clone());
    }
    let (file, answer) = save(&mut s, &dir, "changed.bpmn");
    for _ in &steps {
        run(&mut s, "edit.undo", json!({}));
    }
    let (undone, _) = save(&mut s, &dir, "undone.bpmn");
    assert_eq!(after_root(&undone), after_root(&plain), "{steps:?}");
    (file, answer)
}

fn after_root(file: &str) -> &str {
    file.split_once("<bpmn:definitions ").and_then(|(_, rest)| rest.split_once(">\n")).map_or(file, |(_, rest)| rest)
}

pub(super) fn set(doc: &Document, element: &str, row: &str, value: &str) -> (&'static str, Json) {
    ("shapedata.set", json!({"id": shape_of(doc, 1, element), "row": row, "value": value}))
}

pub(super) fn delete(doc: &Document, element: &str) -> (&'static str, Json) {
    ("shape.delete", json!({"page": 1, "ids": [shape_of(doc, 1, element)]}))
}

#[test]
fn v4_another_trigger_leaves_out_the_date_and_names_the_event_and_the_first_trigger_brings_it_back() {
    let (file, answer) = changed(V1, |doc| vec![set(doc, "W", "BpmnTriggerOrResult", "Message")]);
    let wait = part(&file, "W");
    assert!(wait.contains(r#"<bpmn:messageEventDefinition id="W_definition"/>"#) && !wait.contains("timeDate"), "{wait}");
    assert_eq!(left(&answer), counted(1, &["Wait"]));

    let (file, answer) = changed(V1, |doc| {
        let message = set(doc, "W", "BpmnTriggerOrResult", "Message");
        vec![message, set(doc, "W", "BpmnTriggerOrResult", "Timer")]
    });
    assert!(part(&file, "W").contains("2027-03-01T08:00:00Z"), "{file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn v4_a_default_flow_keeps_the_condition_and_takes_the_default_from_the_other() {
    let (file, answer) = changed(V1, |doc| vec![set(doc, "F2", "BpmnConditionType", "Default")]);
    assert!(part(&file, "G").contains(r#" default="F2""#), "{file}");
    let flow = part(&file, "F2");
    assert!(flow.contains("total &gt; 100") && flow.contains(r#"evaluatesToTypeRef="ty:Flag""#), "{flow}");
    assert_eq!(part(&file, "F3"), r#"<bpmn:sequenceFlow id="F3" sourceRef="G" targetRef="T"/>"#);
    assert_eq!(left(&answer), None);
}

#[test]
fn v4_a_send_task_keeps_the_implementation_of_the_service_task_and_a_user_task_does_not() {
    let (file, answer) = changed(V1, |doc| vec![set(doc, "T", "BpmnTaskType", "Send")]);
    let task = part(&file, "T");
    assert!(task.starts_with(r#"<bpmn:sendTask id="T" name="Ship" implementation="http://example.com/ship">"#), "{task}");
    assert_eq!(left(&answer), None);

    let (file, answer) = changed(V1, |doc| vec![set(doc, "T", "BpmnTaskType", "User")]);
    let task = part(&file, "T");
    assert!(task.starts_with(r#"<bpmn:userTask id="T" name="Ship">"#), "{task}");
    assert_eq!(left(&answer), counted(1, &["Ship"]));
}

#[test]
fn v4_a_deleted_task_takes_its_details_with_it_and_says_nothing() {
    let (file, answer) = changed(V1, |doc| vec![delete(doc, "T")]);
    assert!(!file.contains("implementation"), "{file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn v4_the_condition_stays_when_the_flow_ends_elsewhere_and_the_gateway_follows_the_flows() {
    let (file, answer) = changed(V1, |doc| {
        let params = json!({"page": 1, "id": shape_of(doc, 1, "F2"), "end": "end", "target": {"id": shape_of(doc, 1, "T")}});
        vec![("connector.reconnect", params)]
    });
    let flow = part(&file, "F2");
    assert!(flow.contains(r#"targetRef="T""#) && flow.contains("total &gt; 100"), "{flow}");
    assert!(part(&file, "G").contains(r#"gatewayDirection="Diverging""#), "{file}");
    assert_eq!(left(&answer), None);

    let (file, answer) = changed(V1, |doc| vec![delete(doc, "F3")]);
    assert!(part(&file, "G").contains(r#"gatewayDirection="Diverging""#), "{file}");
    assert_eq!(left(&answer), None);

    let (file, answer) = changed(V1, |doc| {
        let params = json!({"page": 1, "from": {"id": shape_of(doc, 1, "W")}, "to": {"id": shape_of(doc, 1, "G")}});
        vec![("connector.add", params)]
    });
    assert!(part(&file, "G").contains(r#"gatewayDirection="Mixed""#), "{file}");
    assert_eq!(left(&answer), None);
}

/// The word of `gatewayDirection` follows the flows, and a gateway that had none gets none.
#[test]
fn v5_the_direction_of_a_gateway_follows_its_flows() {
    let inside = concat!(
        r#"<bpmn:process id="P"><bpmn:task id="A"/><bpmn:task id="B"/><bpmn:task id="C"/><bpmn:task id="D"/>"#,
        r#"<bpmn:parallelGateway id="J" gatewayDirection="Converging"/><bpmn:parallelGateway id="K"/>"#,
        r#"<bpmn:sequenceFlow id="F1" sourceRef="A" targetRef="J"/><bpmn:sequenceFlow id="F2" sourceRef="B" targetRef="J"/>"#,
        r#"<bpmn:sequenceFlow id="F3" sourceRef="J" targetRef="C"/><bpmn:sequenceFlow id="F4" sourceRef="K" targetRef="D"/></bpmn:process>"#,
    );
    let boxes = [
        ("A", 0, 0, 100, 80),
        ("B", 0, 150, 100, 80),
        ("J", 200, 100, 50, 50),
        ("C", 350, 0, 100, 80),
        ("D", 350, 150, 100, 80),
        ("K", 200, 250, 50, 50),
    ];
    let lines = [("F1", [100, 40], [200, 125]), ("F2", [100, 190], [200, 125]), ("F3", [250, 125], [350, 40]), ("F4", [250, 275], [350, 190])];
    let file = composed(inside, "P", &boxes, &lines);
    let flow = |doc: &Document, from: &str, to: &str| {
        ("connector.add", json!({"page": 1, "from": {"id": shape_of(doc, 1, from)}, "to": {"id": shape_of(doc, 1, to)}}))
    };
    let (saved, answer) = changed(&file, |doc| vec![flow(doc, "J", "D")]);
    assert!(part(&saved, "J").contains(r#"gatewayDirection="Mixed""#), "{saved}");
    assert_eq!(left(&answer), None);
    let (saved, _) = changed(&file, |doc| vec![flow(doc, "J", "D"), delete(doc, "F1")]);
    assert!(part(&saved, "J").contains(r#"gatewayDirection="Diverging""#), "{saved}");
    let (saved, _) = changed(&file, |doc| vec![flow(doc, "K", "C"), flow(doc, "A", "K")]);
    assert!(!part(&saved, "K").contains("gatewayDirection"), "{saved}");
}

/// A shape dropped on a flow splits it, and both parts have what the flow had. The F2 goes up from G and then right to W. The shape is a gateway, for a plain flow has a
/// condition only where it leaves one.
#[test]
fn e6_both_parts_of_a_split_flow_have_the_condition_and_its_detail() {
    let (file, answer) = changed(V1, |doc| {
        let flow = shape_of(doc, 1, "F2");
        let at = |cell: &str| crate::draw::shapes::edit::num(doc, flow, cell);
        let params = json!({"master": "bpmn.gateway", "page": 1, "x": at("BeginX"), "y": f64::midpoint(at("BeginY"), at("EndY"))});
        vec![("shape.drop", params)]
    });
    assert_eq!(file.matches(r#"evaluatesToTypeRef="ty:Flag""#).count(), 2, "{file}");
    assert_eq!(file.matches("total &gt; 100").count(), 2, "{file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn a_master_shape_with_a_condition_is_a_holder_of_details() {
    let dir = Dir::new();
    let inside = concat!(
        r#"<bpmn:process id="P"><bpmn:exclusiveGateway id="G"/><bpmn:task id="T"/>"#,
        r#"<bpmn:sequenceFlow id="F" sourceRef="G" targetRef="T"><bpmn:conditionExpression>total &gt; 100</bpmn:conditionExpression></bpmn:sequenceFlow></bpmn:process>"#,
    );
    let file = composed(inside, "P", &[("G", 0, 0, 50, 50), ("T", 150, 0, 100, 80)], &[("F", [50, 25], [150, 40])]);
    let (mut s, _) = open(&dir, &file);
    let flow = shape_of(doc(&s), 1, "F");
    run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [flow], "name": "Flow"}));
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [flow]}));
    let info = run(&mut s, "document.inspect", json!({}));
    assert_eq!(info["bpmn_details"]["holders"].as_u64(), Some(1), "{info}");
    let removed = run(&mut s, "document.remove_bpmn_details", json!({}));
    assert_eq!(removed["holders"].as_u64(), Some(1), "{removed}");
    let after = run(&mut s, "document.inspect", json!({}));
    assert!(after.get("bpmn_details").is_none(), "{after}");
}
