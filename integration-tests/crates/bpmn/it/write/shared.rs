//! What the writer works out itself: the flows at a node, the specification of an activity, and the elements that others refer to.

use diacraft_bpmn::write::{Ids, Refusal, write};
use diacraft_container::xml::El;

use super::make::{
    activity, common, data, data_flow, drawn, edge, event, file, flow, key, lane_set, node, nodes, object, one_process, page, process, resource,
    task, text,
};
use super::model::{
    Artifact, Bounds, Called, DataKind, Direction, Key, Node, Plane, Position, Role, RoleKind, Row, Scope, SubProcess, Task, Trigger, Work,
};
use super::{all, by_id, root, texts_of, try_written, written};

/// A sub-process that holds `content`.
fn sub(shape: u32, content: Scope) -> Node {
    node(shape, "", activity(Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content, page_rows: Vec::new() }))
}

fn ids_of(els: &[&El]) -> Vec<String> {
    els.iter().map(|el| el.attr("id").unwrap_or_default().to_owned()).collect()
}

#[test]
fn a_node_lists_its_flows_in_the_order_of_the_file_wherever_they_stand() {
    let pool = |shape| Key::PoolProcess { page: 1, shape };
    let inside = Scope { nodes: vec![task(3, "")], flows: vec![flow(13, 3, 1)], ..Scope::default() };
    let first = Scope { nodes: vec![task(1, ""), sub(2, inside)], flows: vec![flow(15, 4, 1), flow(11, 1, 1), flow(14, 1, 4)], ..Scope::default() };
    let second = Scope { nodes: vec![task(4, "")], flows: vec![flow(12, 4, 1)], ..Scope::default() };
    let file = drawn(file(vec![page(1, Plane::Process, None, vec![process(Key::PageProcess(1), "", first), process(pool(9), "", second)])]));
    let root = root(&file);
    let one = by_id(&root, "activity_1_1");
    // What is in the sub-process stands before the flows of the process.
    assert_eq!(texts_of(one, "bpmn:incoming"), ["flow_1_13", "flow_1_15", "flow_1_11", "flow_1_12"]);
    assert_eq!(texts_of(one, "bpmn:outgoing"), ["flow_1_11", "flow_1_14"]);
    let other = by_id(&root, "activity_1_4");
    assert_eq!(texts_of(other, "bpmn:incoming"), ["flow_1_14"]);
    assert_eq!(texts_of(other, "bpmn:outgoing"), ["flow_1_15", "flow_1_12"]);
}

#[test]
fn an_activity_with_data_has_a_specification_that_names_each_input_and_output() {
    let mut pay = task(1, "");
    pay.inputs = vec![data_flow(11, 2, false), data_flow(12, 3, false)];
    pay.outputs = vec![data_flow(13, 2, false)];
    let mut start = node(4, "", event(Position::Start, &[]));
    start.outputs = vec![data_flow(14, 2, false)];
    let mut end = node(5, "", event(Position::End, &[]));
    end.inputs = vec![data_flow(15, 3, false)];
    let store = data(3, "CRM", DataKind::Store { shared: None });
    let file = one_process(Scope { nodes: vec![pay, start, end, task(6, "")], data: vec![object(2, "", ""), store], ..Scope::default() });
    let root = root(&file);
    let io = by_id(&root, "activity_1_1_io");
    assert_eq!(
        ids_of(&io.elements().collect::<Vec<_>>()),
        ["flow_1_11_port", "flow_1_12_port", "flow_1_13_port", "activity_1_1_inputs", "activity_1_1_outputs"]
    );
    assert_eq!(texts_of(by_id(&root, "activity_1_1_inputs"), "bpmn:dataInputRefs"), ["flow_1_11_port", "flow_1_12_port"]);
    assert_eq!(texts_of(by_id(&root, "activity_1_1_outputs"), "bpmn:dataOutputRefs"), ["flow_1_13_port"]);
    let ends = |id| {
        let el = by_id(&root, id);
        (el.local().to_owned(), texts_of(el, "bpmn:sourceRef").concat(), texts_of(el, "bpmn:targetRef").concat())
    };
    let is = |name: &str, source: &str, target: &str| (name.to_owned(), source.to_owned(), target.to_owned());
    assert_eq!(ends("flow_1_12"), is("dataInputAssociation", "data_1_3", "flow_1_12_port"));
    assert_eq!(ends("flow_1_13"), is("dataOutputAssociation", "flow_1_13_port", "data_1_2"));
    assert_eq!(texts_of(by_id(&root, "event_1_4_outputs"), "bpmn:dataOutputRefs"), ["flow_1_14_port"]);
    assert_eq!(texts_of(by_id(&root, "event_1_5_inputs"), "bpmn:dataInputRefs"), ["flow_1_15_port"]);
    assert_eq!((all(&root, "bpmn:ioSpecification").len(), all(&root, "bpmn:inputSet").len(), all(&root, "bpmn:outputSet").len()), (1, 2, 2));
}

#[test]
fn the_category_holds_each_value_once_for_groups_and_flow_elements_alike() {
    let in_categories = |mut step: Node, names: &[&str]| {
        step.common.categories = names.iter().map(|name| text(name)).collect();
        step
    };
    let group = |shape, value| Artifact::Group { common: common(key(shape), ""), value: text(value) };
    let mut content = Scope {
        nodes: vec![in_categories(task(1, ""), &["Red", "Late", ""]), in_categories(task(2, ""), &["Late", "La\u{1}te"])],
        artifacts: vec![group(3, "Red"), group(4, "Review"), group(5, "Review"), group(6, "")],
        ..Scope::default()
    };
    let file = one_process(content.clone());
    let root = root(&file);
    let category = by_id(&root, "category");
    let values: Vec<_> = category.elements().map(|value| (value.attr("id").unwrap(), value.attr("value").unwrap())).collect();
    assert_eq!(values, [("category_value_1", "Red"), ("category_value_2", "Late"), ("artifact_1_4_value", "Review")]);
    assert_eq!((category.attr("name"), all(&root, "bpmn:category").len()), (None, 1));
    assert_eq!(texts_of(by_id(&root, "activity_1_1"), "bpmn:categoryValueRef"), ["category_value_1", "category_value_2"]);
    assert_eq!(texts_of(by_id(&root, "activity_1_2"), "bpmn:categoryValueRef"), ["category_value_2", "category_value_2"]);
    let groups = [3, 4, 5, 6].map(|shape| by_id(&root, &format!("artifact_1_{shape}")).attr("categoryValueRef"));
    assert_eq!(groups, [Some("category_value_1"), Some("artifact_1_4_value"), Some("artifact_1_4_value"), None]);
    assert_eq!(try_written(&file).unwrap().dropped, 1);

    content.nodes.clear();
    content.artifacts.clear();
    assert!(!written(&one_process(content)).contains("category"));
}

#[test]
fn references_that_share_a_word_have_one_data_object_in_a_process_and_one_store_in_the_file() {
    let store = |shape, name| data(shape, name, DataKind::Store { shared: Some(text("w")) });
    let mut many = object(5, "", "w");
    many.kind = DataKind::Object { is_collection: true, state: text(""), shared: Some(text("w")) };
    let inside = Scope { data: vec![object(4, "", "w"), object(6, "", "in"), object(7, "", "in")], ..Scope::default() };
    let first = Scope { nodes: vec![sub(1, inside)], data: vec![object(2, "", "w"), object(3, "", ""), many, store(8, "CRM")], ..Scope::default() };
    let second = Scope { data: vec![object(10, "", "w"), store(11, "Other")], ..Scope::default() };
    let pool = Key::PoolProcess { page: 1, shape: 9 };
    let file = drawn(file(vec![page(1, Plane::Process, None, vec![process(Key::PageProcess(1), "", first), process(pool, "", second)])]));
    let root = root(&file);
    let objects = |id: &str| {
        let of = by_id(&root, id);
        of.elements()
            .filter(|el| el.local() == "dataObject")
            .map(|el| (el.attr("id").unwrap().to_owned(), el.attr("isCollection").is_some()))
            .collect::<Vec<_>>()
    };
    let is = |id: &str, is_collection| (id.to_owned(), is_collection);
    // One that the process and its sub-process both refer to stands in the process, where both see it.
    // Each has the id that its references share, when no other thing of the file has it: a later one has one made.
    assert_eq!(objects("process_1"), [is("w", true), is("data_1_3_object", false)]);
    assert_eq!(objects("activity_1_1"), [is("in", false)]);
    assert_eq!(objects("process_1_9"), [is("data_1_10_object", false)]);
    let refers = [2, 3, 4, 5, 6, 7, 10].map(|shape| by_id(&root, &format!("data_1_{shape}")).attr("dataObjectRef").unwrap().to_owned());
    assert_eq!(refers, ["w", "data_1_3_object", "w", "w", "in", "in", "data_1_10_object"]);
    let stores: Vec<_> = all(&root, "bpmn:dataStore").iter().map(|el| (el.attr("id"), el.attr("name"))).collect();
    assert_eq!(stores, [(Some("data_1_8_store"), Some("CRM"))]);
    assert_eq!(by_id(&root, "data_1_11").attr("dataStoreRef"), Some("data_1_8_store"));
}

#[test]
fn the_roles_of_an_activity_name_the_resources_of_the_file() {
    let role = |kind, resource| Role { kind, resource };
    let (clerk, printer, boss) = (Key::Resource(1), Key::Resource(3), Key::OtherResource(1));
    let mut pay = task(20, "");
    pay.roles = vec![
        role(RoleKind::Informed, printer),
        role(RoleKind::Informed, boss),
        role(RoleKind::Responsible, clerk),
        role(RoleKind::Simulation, printer),
    ];
    let mut file = nodes(vec![pay]);
    file.resources = vec![resource(clerk, "Clerk", false), resource(printer, "Printer", true), resource(boss, "Boss", false)];
    let ids = Ids::of(&file);
    let root = root(&file);
    let resources: Vec<_> =
        all(&root, "bpmn:resource").iter().map(|el| (el.attr("id").unwrap(), el.attr("name").unwrap(), el.attr("diacraft:kind"))).collect();
    assert_eq!(resources, [("resource_1", "Clerk", None), ("resource_3", "Printer", Some("Entity")), ("resource_other_1", "Boss", None)]);
    let roles: Vec<_> = by_id(&root, "activity_1_20")
        .elements()
        .filter(|el| ["performer", "resourceRole"].contains(&el.local()))
        .map(|el| (el.local(), el.attr("id").unwrap(), el.attr("name").unwrap(), texts_of(el, "bpmn:resourceRef").concat()))
        .collect();
    assert_eq!(
        roles,
        [
            ("performer", "activity_1_20_responsible_1", "Responsible", "resource_1".to_owned()),
            ("resourceRole", "activity_1_20_informed_3", "Informed", "resource_3".to_owned()),
            ("resourceRole", "activity_1_20_informed_other_1", "Informed", "resource_other_1".to_owned()),
            ("resourceRole", "activity_1_20_simulation_3", "Simulation", "resource_3".to_owned()),
        ]
    );
    assert_eq!(ids.role(key(20), &role(RoleKind::Responsible, clerk)), Some("activity_1_20_responsible_1"));
    assert_eq!(ids.role(key(20), &role(RoleKind::Accountable, clerk)), None);
}

#[test]
fn the_rows_of_an_element_and_of_its_page_stand_in_its_extension() {
    let row = |name: &str| Row { name: text(name), ..Row::default() };
    let cost = Row {
        label: Some(text("Cost of it")),
        kind: Some(text("number")),
        value: Some(text("12.5")),
        unit: Some(text("EUR")),
        format: Some(text("0.0")),
        prompt: Some(text("")),
        sort: Some(text("2")),
        is_hidden: Some(false),
        asks: Some(true),
        calendar: Some(text("0")),
        language: Some(text("en-US")),
        ..row("Cost")
    };
    let mut file = nodes(vec![task(1, "")]);
    file.pages[0].processes[0].content.nodes[0].common.rows = vec![cost, row("Empty")];
    file.pages[0].processes[0].page_rows = vec![row("BpmnVersion")];
    file.pages[0].processes[0].common.rows = vec![row("Own")];
    let text = written(&file);
    let rows = r#"        <diacraft:shapeData>
          <diacraft:row name="Cost" label="Cost of it" type="number" value="12.5" unit="EUR" format="0.0" prompt="" sort="2" hidden="false" ask="true" calendar="0" language="en-US"/>
          <diacraft:row name="Empty"/>
        </diacraft:shapeData>
"#;
    assert!(text.contains(rows), "{text}");
    let both = r#"    <bpmn:extensionElements>
      <diacraft:shapeData>
        <diacraft:row name="Own"/>
      </diacraft:shapeData>
      <diacraft:pageData>
        <diacraft:row name="BpmnVersion"/>
      </diacraft:pageData>
    </bpmn:extensionElements>
"#;
    assert!(text.contains(both), "{text}");
}

#[test]
fn the_leader_of_an_annotation_has_the_annotations_id_and_its_edge_too() {
    let leader = Key::Leader { page: 1, shape: 5 };
    let line = Artifact::Association { common: common(leader, ""), source: key(5), target: key(1), direction: Direction::None };
    let note = Artifact::Annotation { common: common(key(5), ""), text: text("Mind this") };
    let mut file = one_process(Scope { nodes: vec![task(1, "")], artifacts: vec![line, note], ..Scope::default() });
    file.kept = vec![(key(5), text("Note"))];
    let root = root(&file);
    let line = by_id(&root, "Note_line");
    assert_eq!(["sourceRef", "targetRef", "associationDirection"].map(|name| line.attr(name)), [Some("Note"), Some("activity_1_1"), Some("None")]);
    assert_eq!(by_id(&root, "Note_line_di").attr("bpmnElement"), Some("Note_line"));
}

#[test]
fn a_second_lane_set_of_a_sub_process_gets_an_id_of_its_own() {
    let content = Scope { lanes: vec![lane_set("Shop", Vec::new()), lane_set("Bank", Vec::new())], ..Scope::default() };
    let root = root(&nodes(vec![sub(1, content)]));
    let sets: Vec<_> = all(&root, "bpmn:laneSet").iter().map(|el| (el.attr("id").unwrap(), el.attr("name").unwrap())).collect();
    assert_eq!(sets, [("activity_1_1_lanes", "Shop"), ("activity_1_1_lanes_1", "Bank")]);
}

#[test]
fn an_edge_and_a_shape_say_how_they_look() {
    let mut file = one_process(Scope { nodes: vec![task(1, "")], flows: vec![flow(2, 1, 1)], ..Scope::default() });
    let label = Bounds { x: 48.0, y: 122.4, width: 96.0, height: 24.0 };
    let diagram = &mut file.pages[0].diagram;
    diagram.shapes[0].label = Some(Some(label));
    diagram.shapes[0].is_expanded = Some(false);
    diagram.shapes[0].has_marker = Some(true);
    diagram.shapes[0].is_horizontal = Some(true);
    diagram.shapes[0].look.fill = Some([255, 204, 0]);
    diagram.shapes[0].look.line = Some([0, 51, 102]);
    diagram.shapes[0].look.text = Some([1, 2, 3]);
    let mut line = edge(key(2), &[(1.0, 2.0), (3.0, 4.5)]);
    line.name = text("see");
    line.is_initiating = Some(false);
    line.look.line = Some([171, 205, 239]);
    // No label, so the color of its text is said nowhere.
    line.look.text = Some([9, 9, 9]);
    diagram.edges = vec![line];
    let text = written(&file);
    let shape = r##"      <bpmndi:BPMNShape id="activity_1_1_di" bpmnElement="activity_1_1" isHorizontal="true" isExpanded="false" isMarkerVisible="true" color:background-color="#ffcc00" color:border-color="#003366">
        <dc:Bounds x="100" y="100" width="80" height="60"/>
        <bpmndi:BPMNLabel color:color="#010203">
          <dc:Bounds x="48" y="122.4" width="96" height="24"/>
        </bpmndi:BPMNLabel>
      </bpmndi:BPMNShape>
"##;
    assert!(text.contains(shape), "{text}");
    let line = r##"      <bpmndi:BPMNEdge id="flow_1_2_di" bpmnElement="flow_1_2" messageVisibleKind="non_initiating" diacraft:name="see" color:border-color="#abcdef">
        <di:waypoint x="1" y="2"/>
        <di:waypoint x="3" y="4.5"/>
      </bpmndi:BPMNEdge>
"##;
    assert!(text.contains(line), "{text}");
}

#[test]
fn a_file_that_names_what_it_does_not_hold_is_not_written() {
    let words = |file| try_written(&file).unwrap_err().to_string();
    let content = |flows| Scope { nodes: vec![task(1, "")], flows, ..Scope::default() };
    let nothing = "this drawing could not be saved as a process model: targetRef names nothing";
    assert_eq!(words(one_process(content(vec![flow(2, 1, 7)]))), nothing);
    let port = data(3, "", DataKind::Input { is_collection: false, state: text("") });
    let inside = words(nodes(vec![sub(1, Scope { data: vec![port], ..Scope::default() })]));
    assert!(inside.ends_with("an input or an output of a process stands in a sub-process"), "{inside}");
    let mut start = node(1, "", event(Position::Start, &[Trigger::Timer]));
    start.inputs = vec![data_flow(4, 2, false)];
    let wrong = words(one_process(Scope { nodes: vec![start], data: vec![object(2, "", "")], ..Scope::default() }));
    assert!(wrong.contains("data goes into an event that catches"), "{wrong}");
    let mut wait = node(1, "", super::model::NodeKind::Gateway(super::model::Gateway::EventBased));
    wait.default = Some(key(2));
    let wrong = words(one_process(Scope { nodes: vec![wait], flows: vec![flow(2, 1, 1)], ..Scope::default() }));
    assert!(wrong.contains("has a default flow"), "{wrong}");
    // The ids of another file.
    let file = nodes(vec![task(1, "")]);
    let error = write(&file, &Ids::of(&nodes(Vec::new())), None).unwrap_err();
    assert_eq!(error, Refusal::Fault("an element has no id".to_owned()));
    let mut call = nodes(vec![node(1, "", activity(Work::Call(Called::Process(Key::PageProcess(4)))))]);
    assert!(words(call.clone()).ends_with("calledElement names nothing"));
    call.pages[0].processes[0].content.nodes[0] = node(1, "", activity(Work::Call(Called::GlobalTask(Task::User))));
    assert!(try_written(&call).is_ok());
}

#[test]
fn sub_processes_stand_at_most_thirty_two_deep_in_one_another() {
    let nested = |depth: u32| (2..=depth).fold(sub(1, Scope::default()), |inner, shape| sub(shape, Scope { nodes: vec![inner], ..Scope::default() }));
    let file = nodes(vec![nested(32)]);
    let drawing = diacraft_bpmn::read(written(&file).as_bytes(), 1 << 28).unwrap();
    assert_eq!(drawing.pages[0].nodes.len(), 32);
    let words = "this drawing has more than 32 sub-processes one inside the next, the most that DiaCraft writes into one process model";
    assert_eq!(try_written(&nodes(vec![nested(33)])).unwrap_err(), Refusal::Limit(words.to_owned()));
}
