//! The ids that a drawing keeps from an opened file, and those that are made beside them.

use super::*;

fn id_of(out: &Out, name: &str) -> String {
    out.node(name).attr("id").unwrap().to_owned()
}

#[test]
fn v2_the_older_of_two_shapes_keeps_an_id_and_the_others_get_new_ones() {
    let mut d = Drawing::new();
    let start = d.drop(1, "start-event", "S");
    let tasks = ["First", "Copy", "Third"].map(|name| d.drop(1, "task", name));
    for (id, kept) in tasks.into_iter().zip(["T1", "T1", "9 x"]) {
        d.say(1, id, "BpmnId", kept);
    }
    run(&mut d.s, "shape.order", json!({"page": 1, "ids": [tasks[1]], "to": "back"}));
    let out = d.export();
    assert_eq!(id_of(&out, "First"), "T1");
    assert_eq!(out.drawn("First").attr("id"), Some("T1_di"));
    assert_eq!(["Copy", "Third"].map(|name| id_of(&out, name)), [1, 2].map(|at: usize| format!("activity_1_{}", tasks[at])));
    out.assert_noted("bpmn_write_id_replaced", 2, &["T1", "9 x"]);

    let fourth = d.drop(1, "task", "Fourth");
    d.say(1, fourth, "BpmnId", &format!("event_1_{start}"));
    let out = d.export();
    assert_eq!((id_of(&out, "Fourth"), id_of(&out, "S")), (format!("event_1_{start}"), format!("event_1_{start}_1")));
}

/// A kept id that a new page would get.
#[test]
fn e3_the_process_of_a_new_page_makes_way_for_a_kept_id() {
    let mut d = Drawing::new();
    d.drop(1, "task", "T");
    let second = d.page("Second");
    d.drop(second, "task", "U");
    d.keep(&json!({"page": 1}), "bpmn_process_id", &format!("process_{second}"));
    let out = d.export();
    let ids: Vec<_> = out.all("process").into_iter().map(|process| process.attr("id").unwrap()).collect();
    assert_eq!(ids, [format!("process_{second}"), format!("process_{second}_1")]);
    assert_eq!(out.classes(), [""; 0], "an id that is made is not one that was replaced");
}

/// Every id that a drawing keeps is in the file again, and so is its namespace.
#[test]
fn each_kept_id_comes_back() {
    let mut d = Drawing::new();
    let (shop, desk) = d.pool(1, "Shop", 5.0);
    d.write(1, desk, "Desk");
    let task = d.put(1, desk, "task", "T");
    d.drop(1, "task", "Outside");
    let document = json!({"document": true});
    for (at, row, value) in [
        (&document, "bpmn_definitions_id", "Defs"),
        (&document, "bpmn_target_namespace", "http://example.com/a"),
        (&json!({"page": 1}), "bpmn_collaboration_id", "Together"),
        (&json!({"page": 1}), "bpmn_diagram_id", "Dia"),
        (&json!({"page": 1}), "bpmn_process_id", "Rest"),
        (&json!({"page": 1, "id": shop}), "bpmn_process_id", "Selling"),
    ] {
        d.keep(at, row, value);
    }
    for (id, kept) in [(shop, "Shop_Pool"), (desk, "Shop_Desk"), (task, "Task_a")] {
        d.say(1, id, "BpmnId", kept);
    }
    let out = d.export();
    assert_eq!((out.root.attr("id"), out.root.attr("targetNamespace")), (Some("Defs"), Some("http://example.com/a")));
    assert_eq!(out.root.child("BPMNDiagram").and_then(|diagram| diagram.attr("id")), Some("Dia"));
    assert_eq!(out.planes(), [("Page-1".to_owned(), "Together".to_owned())]);
    let pool = out.with_id("Shop_Pool");
    assert_eq!((pool.local(), pool.attr("processRef")), ("participant", Some("Selling")));
    assert_eq!(outline(out.with_id("Rest")), "process Page-1 [task Outside]");
    let selling = out.with_id("Selling");
    assert_eq!((outline(selling), out.with_id("Shop_Desk").local()), ("process [task T]".to_owned(), "lane"));
    assert_eq!(id_of(&out, "T"), "Task_a");
    assert_eq!(out.classes(), [""; 0]);
}

/// The flows, the data, the messages and the artifacts keep their ids, and what is made for one of them is called after it.
#[test]
fn each_flow_and_what_stands_beside_the_steps_keeps_its_id() {
    let mut d = Drawing::new();
    let [task, next] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let [data, message, note, group] = ["data-object", "message", "text-annotation", "group"].map(|master| d.drop(1, master, "Words"));
    let goes = d.flow(1, "sequence-flow", "", [task, next]);
    let gives = d.flow(1, "data-association", "", [data, task]);
    let says = d.flow(1, "association", "", [note, task]);
    let kept = [(data, "Order"), (message, "Ask"), (note, "Mind"), (group, "Frame"), (goes, "Goes"), (gives, "Gives"), (says, "Says")];
    for (id, kept) in kept {
        d.say(1, id, "BpmnId", kept);
    }
    let out = d.export();
    let locals = ["dataObjectReference", "message", "textAnnotation", "group", "sequenceFlow", "dataInputAssociation", "association"];
    assert_eq!(kept.map(|(_, id)| out.with_id(id).local()), locals);
    assert_eq!(out.with_id("Order").attr("dataObjectRef"), Some("Order_object"));
    assert_eq!(ends(out.with_id("Gives")), ["Order", "Gives_port"]);
    assert_eq!(["Goes", "Gives", "Says"].map(|id| out.edge(id).attr("bpmnElement")), ["Goes", "Gives", "Says"].map(Some));
    assert_eq!(out.classes(), [""; 0]);
    let again = out.opened().export();
    assert_eq!(kept.map(|(_, id)| again.with_id(id).local()), locals, "and once more");
}

/// The row of the name goes in DiaCraft's data when it says something else than the shape does, and only then.
#[test]
fn the_row_of_the_name_goes_there_and_back_when_it_says_something_else() {
    let mut d = Drawing::new();
    let [paid, same, unnamed] = ["Pay now", "Ask", "Wait"].map(|name| d.drop(1, "task", name));
    let order = d.drop(1, "data-object", "Order");
    let says = d.flow(1, "association", "see", [paid, order]);
    for (id, word) in [(paid, "Pay"), (same, "Ask"), (unnamed, ""), (order, "Order"), (says, "see")] {
        d.say(1, id, "BpmnName", word);
    }
    let out = d.export();
    let rows: Vec<_> = everything(&out.root).into_iter().filter(|el| el.is("row") && el.attr("name") == Some("BpmnName")).collect();
    assert_eq!(rows.iter().map(|row| row.attr("value")).collect::<Vec<_>>(), [Some("Pay")]);
    let mut again = out.opened();
    let shape = id_at(&again.told(1, "Pay now"), "shape");
    assert_eq!(run(&mut again.s, "sheet.cell", json!({"page": 1, "id": shape, "cell": "Prop.BpmnName"}))["value"], "Pay");
}
