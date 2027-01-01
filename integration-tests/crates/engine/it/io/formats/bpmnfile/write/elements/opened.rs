//! A file that is opened and written again has the elements it had.

use super::*;

const HEAD: &str = r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" id="Defs" targetNamespace="urn:t">"#;

/// A process with an expanded sub-process: a start event, a task, the flow between them, an order, a note on the task and a smaller sub-process with a task of its own.
const MODEL: &str = r#"<bpmn:process id="Proc" name="Order"><bpmn:subProcess id="Outer" name="Outer"><bpmn:startEvent id="Go" name="Go"/><bpmn:task id="Look" name="Look"/>
    <bpmn:sequenceFlow id="Then" sourceRef="Go" targetRef="Look"/><bpmn:dataObjectReference id="Paper" name="Paper"/><bpmn:textAnnotation id="Note"><bpmn:text>Twice</bpmn:text></bpmn:textAnnotation>
    <bpmn:association id="Says" sourceRef="Note" targetRef="Look"/>
    <bpmn:subProcess id="Inner" name="Inner"><bpmn:userTask id="Sign" name="Sign"/></bpmn:subProcess></bpmn:subProcess><bpmn:task id="Pay" name="Pay"/></bpmn:process>"#;

/// Where each element is: its id, whether it is an expanded sub-process, and its box.
const PLACES: [(&str, bool, [u32; 4]); 8] = [
    ("Outer", true, [100, 100, 600, 400]),
    ("Go", false, [120, 200, 36, 36]),
    ("Look", false, [200, 180, 100, 80]),
    ("Paper", false, [220, 380, 40, 50]),
    ("Note", false, [200, 120, 100, 30]),
    ("Inner", true, [350, 150, 300, 300]),
    ("Sign", false, [400, 250, 100, 80]),
    ("Pay", false, [800, 200, 100, 80]),
];

fn file() -> String {
    let shape = |(id, is_expanded, [x, y, width, height]): (&str, bool, [u32; 4])| {
        let expanded = if is_expanded { r#" isExpanded="true""# } else { "" };
        let bounds = format!(r#"<dc:Bounds x="{x}" y="{y}" width="{width}" height="{height}"/>"#);
        format!(r#"<bpmndi:BPMNShape id="{id}_di" bpmnElement="{id}"{expanded}>{bounds}</bpmndi:BPMNShape>"#)
    };
    let shapes: String = PLACES.into_iter().map(shape).collect();
    let edges = ["Then", "Says"].map(|id| format!(r#"<bpmndi:BPMNEdge id="{id}_di" bpmnElement="{id}"/>"#)).concat();
    let diagram = format!(
        r#"<bpmndi:BPMNDiagram id="Dia" name="Order"><bpmndi:BPMNPlane id="Pla" bpmnElement="Proc">{shapes}{edges}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#
    );
    format!("{HEAD}{MODEL}{diagram}</bpmn:definitions>")
}

/// The steps of an expanded sub-process are its children again, and so are its flow, its data and its note: the open made them members of its shape.
#[test]
fn the_steps_of_an_opened_expanded_sub_process_are_its_children() {
    let dir = Dir::new();
    dir.write("in.bpmn", file().as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("in.bpmn")}));
    let out = Drawing { s, beside: 0 }.export();
    assert_eq!(out.processes(), ["process Order [subProcess Outer [startEvent Go, task Look, subProcess Inner [userTask Sign]], task Pay]"]);
    for id in ["Outer", "Go", "Look", "Paper", "Inner", "Sign", "Pay"] {
        assert_eq!(out.with_id(id).attr("name"), Some(id), "each element has its id again");
    }
    for id in ["Go", "Look", "Then", "Paper", "Note", "Says", "Inner"] {
        assert_eq!(out.holder(id).attr("id"), Some("Outer"), "{id}");
    }
    assert_eq!((out.root.attr("id"), out.planes()), (Some("Defs"), vec![("Order".to_owned(), "Proc".to_owned())]));
    assert_eq!(["Outer", "Inner"].map(|name| out.drawn(name).attr("isExpanded")), [Some("true"); 2]);
}

/// An association from a note to a flow is one again, to that flow, and so it is in the file of the file.
#[test]
fn an_association_to_a_flow_of_an_opened_file_goes_to_that_flow_again() {
    let model = r#"<bpmn:collaboration id="Col"><bpmn:participant id="Shop" name="Shop" processRef="Proc"/><bpmn:participant id="Bank" name="Bank" processRef="Pays"/>
        <bpmn:messageFlow id="Asks" sourceRef="Look" targetRef="Pay"/><bpmn:textAnnotation id="Post"><bpmn:text>By post</bpmn:text></bpmn:textAnnotation>
        <bpmn:association id="OfAsks" sourceRef="Post" targetRef="Asks"/></bpmn:collaboration><bpmn:process id="Proc"><bpmn:startEvent id="Go"/><bpmn:task id="Look" name="Look"/>
        <bpmn:sequenceFlow id="Then" sourceRef="Go" targetRef="Look"/><bpmn:textAnnotation id="Day"><bpmn:text>The same day</bpmn:text></bpmn:textAnnotation>
        <bpmn:association id="OfThen" sourceRef="Then" targetRef="Day"/></bpmn:process><bpmn:process id="Pays"><bpmn:task id="Pay" name="Pay"/></bpmn:process>"#;
    let dir = Dir::new();
    dir.write("in.bpmn", format!("{HEAD}{model}</bpmn:definitions>").as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("in.bpmn")}));
    let out = Drawing { s, beside: 0 }.export();
    let again = out.opened().export();
    for out in [&out, &again] {
        let said = ["OfAsks", "OfThen"].map(|id| (out.with_id(id).local(), ends(out.with_id(id))));
        assert_eq!(said, [("association", ["Post", "Asks"].map(str::to_owned)), ("association", ["Then", "Day"].map(str::to_owned))]);
        assert_eq!(out.holder("OfAsks").local(), "collaboration", "as the message flow is");
    }
}

/// The words of an opened task stand where the master of a task puts them at the size that the file gave it, so that the label has no box.
#[test]
fn the_label_of_an_opened_task_of_another_size_has_no_box() {
    let model = r#"<bpmn:process id="Proc"><bpmn:task id="Look" name="Look"/></bpmn:process><bpmndi:BPMNDiagram id="Dia" resolution="96">
        <bpmndi:BPMNPlane id="Pla" bpmnElement="Proc"><bpmndi:BPMNShape id="Look_di" bpmnElement="Look"><dc:Bounds x="100" y="100" width="100" height="80"/>
        <bpmndi:BPMNLabel/></bpmndi:BPMNShape></bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#;
    let dir = Dir::new();
    dir.write("in.bpmn", format!("{HEAD}{model}</bpmn:definitions>").as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("in.bpmn")}));
    let out = Drawing { s, beside: 0 }.export();
    let shape = out.drawn("Look");
    assert_eq!(["width", "height"].map(|side| shape.child("Bounds").unwrap().attr(side)), [Some("100"), Some("80")]);
    assert!(shape.child("BPMNLabel").is_some_and(|label| label.child("Bounds").is_none()));
}

/// The lists of the model stand as the plane does. An event drawn before the activity it is on, a sub-process drawn after what it holds, a line drawn before a note and
/// an envelope drawn after a message of its own are where the opened drawing has them, so that the file of that drawing is the same one.
#[test]
fn what_was_drawn_in_another_order_is_the_same_file_the_second_time() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut d = Drawing::new();
    let late = d.drop(1, "intermediate-event", "Late");
    d.say(1, late, "BpmnTriggerOrResult", "Timer");
    let [inside, task] = ["Inside", "T"].map(|name| d.drop(1, "task", name));
    let wide = d.drop_at(1, "expanded-sub-process", "X", [5.0, 5.0]);
    run(&mut d.s, "container.add_member", json!({"page": 1, "ids": [inside], "container": wide}));
    run(&mut d.s, "container.attach_edge", json!({"page": 1, "id": late, "container": wide, "edge": "bottom"}));
    // Each task stands in its lane, for where it stands is what a reader goes by.
    let pools = [("Shop", "Asking", 16.0), ("Bank", "Asked", 26.0)];
    for (name, _, y) in pools {
        d.pool(1, name, y);
    }
    let [asking, asked] = pools.map(|(_, name, y)| d.drop_at(1, "task", name, [5.0, y]));
    let asks = d.flow(1, "message-flow", "asks", [asking, asked]);
    let [_, on_flow] = ["Alone", "Invoice"].map(|text| d.drop(1, "message", text));
    d.pin(1, on_flow, asks);
    let first = d.drop(1, "text-annotation", "First");
    let says = d.flow(1, "association", "", [first, task]);
    let second = d.drop(1, "text-annotation", "Second");
    let tells = d.flow(1, "association", "", [second, task]);
    run(&mut d.s, "shape.order", json!({"page": 1, "ids": [tells, says], "to": "back"}));

    let out = d.export();
    assert_eq!(out.classes(), [""; 0]);
    assert_eq!(out.processes()[0], "process Page-1 [subProcess X [task Inside], boundaryEvent Late, task T]");
    assert_eq!(out.all("message").into_iter().map(name).collect::<Vec<_>>(), ["Invoice", "Alone"]);
    let again = out.opened().export();
    let text = |out: &Out| String::from_utf8(out.dir.read("a.bpmn")).unwrap();
    assert_eq!(text(&again), text(&out));
}

/// A drawing of a task in the expanded sub-processes `layers`, outermost first, drawn in the order `order` names them.
fn nested(layers: &[&str], order: &[&str]) -> Drawing {
    let mut d = Drawing::new();
    let mut ids: Vec<(&str, u32)> = Vec::new();
    for (at, &name) in order.iter().enumerate() {
        let master = if name == "Task" { "task" } else { "expanded-sub-process" };
        let id = d.drop_at(1, master, name, [2.0 + 8.0 * at as f64, 2.0]);
        ids.push((name, id));
    }
    let id = |name: &str| ids.iter().find_map(|(known, id)| (*known == name).then_some(*id)).unwrap();
    let mut member = "Task";
    for container in layers.iter().rev().copied() {
        run(&mut d.s, "container.add_member", json!({"page": 1, "ids": [id(member)], "container": id(container)}));
        member = container;
    }
    d
}

/// The names of `shapes` as the plane shows them, in the order of the file.
fn shown_names(out: &Out, shapes: &[&str]) -> Vec<String> {
    let ids: Vec<String> = shapes.iter().map(|&name| out.node(name).attr("id").unwrap().to_owned()).collect();
    let names = |id: &str| {
        ids.iter().position(|known| known.as_str() == id).map_or_else(|| id.to_owned(), |at| shapes.get(at).copied().unwrap_or_default().to_owned())
    };
    out.shown().into_iter().map(names).collect()
}

/// Every order of `items`, each once.
fn orders(items: &[&'static str]) -> Vec<Vec<&'static str>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut found = Vec::new();
    for (at, &item) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(at);
        for mut tail in orders(&rest) {
            let mut one = vec![item];
            one.append(&mut tail);
            found.push(one);
        }
    }
    found
}

#[test]
fn a_task_drawn_before_nested_sub_processes_is_saved_outermost_first() {
    let mut d = nested(&["Outer", "Inner"], &["Task", "Inner", "Outer"]);
    let out = d.export();
    let shown = shown_names(&out, &["Outer", "Inner", "Task"]);
    assert_eq!(
        shown.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Outer", "Inner", "Task"],
        "{}",
        String::from_utf8_lossy(&out.dir.read("a.bpmn"))
    );
}

#[test]
fn nested_sub_processes_are_saved_outermost_first_in_every_order_drawn() {
    let shapes = ["Outer", "Middle", "Inner", "Task"];
    let every = orders(&shapes);
    assert_eq!(every.len(), 24);
    for order in every {
        let mut d = nested(&["Outer", "Middle", "Inner"], &order);
        let out = d.export();
        let shown = shown_names(&out, &shapes);
        assert_eq!(shown.iter().map(String::as_str).collect::<Vec<_>>(), shapes, "drawn in the order {order:?}");
    }
}

#[test]
fn a_drawing_drawn_in_the_right_order_gives_the_same_bytes_as_before() {
    let mut d = nested(&["Outer", "Middle", "Inner"], &["Outer", "Middle", "Inner", "Task"]);
    let out = d.export();
    let shown = shown_names(&out, &["Outer", "Middle", "Inner", "Task"]);
    assert_eq!(shown.iter().map(String::as_str).collect::<Vec<_>>(), ["Outer", "Middle", "Inner", "Task"]);
    let again = out.opened().export();
    let bytes = |out: &Out| out.dir.read("a.bpmn");
    assert_eq!(bytes(&again), bytes(&out));
}
