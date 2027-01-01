//! Which shape, connector or page holds the settings of an element: an attribute and an element on each that the table names.

use diacraft_bpmn::model::{Of, Settings, Trigger};
use diacraft_bpmn::notes::class;

use super::{
    ACME, attribute, both, detailed, diagram, drawn, edge_with, file, file_with, label, link, marked, marks, node, only, process, read, said,
    settings, shape, shape_with,
};

/// The shape of `of` with the settings `word` on it and those of `named` on its label.
fn figure(of: &str, word: &str, named: &str) -> String {
    let [more, inside] = marks(word);
    shape_with(of, &more, &format!("{inside}{}", label(named)))
}

/// What is said when the first program has settings and all of them are kept.
fn kept() -> Vec<(&'static str, u64, Vec<&'static str>)> {
    vec![(class::SETTINGS_KEPT, 1, vec![ACME])]
}

#[test]
fn the_document_holds_those_of_the_root_and_each_resource_its_own() {
    let resources = format!(r#"{}<resource id="R2" name="Judge"/>"#, marked("resource", r#"id="R1" name="Clerk""#, "one", ""));
    let drawing = read(&file_with(r#"id="Defs" acme:at="root""#, &format!(r#"{resources}<process id="P"><task id="T"/></process>"#)));
    assert_eq!(drawing.settings, settings([attribute(Of::Element, "root")]));
    let held: Vec<&Settings> = drawing.resources.iter().map(|resource| &resource.settings).collect();
    assert_eq!(held, [&settings([both(Of::Element, "one")]), &Settings::default()]);
    assert_eq!(said(&drawing), kept());
}

#[test]
fn a_page_holds_those_of_its_diagram_its_plane_its_collaboration_and_its_own_process() {
    let lanes = marked("laneSet", r#"id="Ls""#, "lanes", r#"<lane id="L"/>"#);
    let model = [
        marked("collaboration", r#"id="Co""#, "collaboration", r#"<participant id="B" name="Buyer"/>"#),
        marked("process", r#"id="P""#, "process", &format!(r#"{lanes}<task id="T"/>"#)),
    ];
    let [more, inside] = marks("plane");
    let plane = format!(r#"<d:BPMNPlane id="Pla" bpmnElement="Co" {more}>{inside}{}{}</d:BPMNPlane>"#, shape("B"), shape("T"));
    let drawing = read(&file(&format!(r#"{}<d:BPMNDiagram id="Dia" acme:at="diagram">{plane}</d:BPMNDiagram>"#, model.concat())));
    let page = only(&drawing);
    let parts = [
        attribute(Of::Diagram, "diagram"),
        both(Of::Plane, "plane"),
        both(Of::Collaboration, "collaboration"),
        both(Of::Process, "process"),
        both(Of::Lanes, "lanes"),
    ];
    assert_eq!(page.settings, settings(parts));
    assert_eq!((page.pools.len(), &page.pools[0].settings, &page.nodes[0].settings), (1, &Settings::default(), &Settings::default()));
    assert_eq!(said(&drawing), kept());
}

#[test]
fn a_pool_holds_those_of_its_participant_its_process_and_its_figure_and_a_lane_its_own() {
    let many = marked("participantMultiplicity", r#"maximum="2""#, "many", "");
    let lanes = marked("laneSet", "", "lanes", &marked("lane", r#"id="L" name="Sales""#, "lane", ""));
    let model = [
        format!(r#"<collaboration id="Co">{}</collaboration>"#, marked("participant", r#"id="A" processRef="P""#, "participant", &many)),
        marked("process", r#"id="P""#, "process", &format!(r#"{lanes}<laneSet><lane id="L2"/></laneSet>"#)),
    ]
    .concat();
    let figures = [figure("A", "pool", "pool name"), figure("L", "strip", "strip name")].concat();
    let drawing = read(&file(&format!("{model}{}", diagram("Co", &figures))));
    let page = only(&drawing);
    let parts = [
        both(Of::Element, "participant"),
        both(Of::Multiplicity, "many"),
        both(Of::Process, "process"),
        both(Of::Lanes, "lanes"),
        both(Of::Shape, "pool"),
        both(Of::Label, "pool name"),
    ];
    assert_eq!(page.pools[0].settings, settings(parts));
    assert!(page.pools[0].many);
    let parts = [both(Of::Element, "lane"), both(Of::Shape, "strip"), both(Of::Label, "strip name")];
    assert_eq!(page.pools[0].lanes[0].settings, settings(parts));
    assert_eq!(page.settings, Settings::default(), "the process is the pool's and not the page's");
    assert_eq!(said(&drawing), kept());
}

/// A process whose lanes no participant has is drawn as a pool, which is then the one that holds its settings.
#[test]
fn a_pool_that_is_made_round_lanes_holds_those_of_the_process() {
    let lanes = marked("laneSet", "", "lanes", r#"<lane id="L"/>"#);
    let model = marked("process", r#"id="P""#, "process", &lanes);
    let parts = || settings([both(Of::Process, "process"), both(Of::Lanes, "lanes")]);
    for file in [file(&model), file(&format!("{model}{}", diagram("P", &shape("L"))))] {
        let drawing = read(&file);
        let page = only(&drawing);
        assert_eq!((page.pools.len(), &page.pools[0].settings, &page.settings), (1, &parts(), &Settings::default()));
        assert_eq!(said(&drawing), kept());
    }
}

#[test]
fn a_step_holds_those_of_its_loop_of_what_it_calls_and_of_its_figure() {
    let inside = [marked("laneSet", "", "lanes", ""), marked("standardLoopCharacteristics", "", "again", "")].concat();
    let body = [
        marked("userTask", r#"id="T""#, "task", &marked("multiInstanceLoopCharacteristics", "", "loop", "")),
        marked("callActivity", r#"id="C" calledElement="G""#, "call", ""),
        marked("exclusiveGateway", r#"id="X""#, "gateway", ""),
        marked("subProcess", r#"id="S""#, "sub", &inside),
    ];
    let model = format!("{}<process id=\"P\">{}</process>", marked("globalUserTask", r#"id="G""#, "global", ""), body.concat());
    let figures = [figure("T", "box", "words"), shape("C"), shape("X"), shape("S")].concat();
    let drawing = read(&file(&format!("{model}{}", diagram("P", &figures))));
    let page = only(&drawing);
    let parts = [both(Of::Element, "task"), both(Of::Loop, "loop"), both(Of::Shape, "box"), both(Of::Label, "words")];
    assert_eq!(node(page, "T").settings, settings(parts));
    let call = detailed(both(Of::Element, "call"), "callActivity", r#"<details calledElement="G"/>"#);
    let global = detailed(both(Of::Behind, "global"), "globalUserTask", r#"<details id="G"/>"#);
    assert_eq!(node(page, "C").settings, settings([call, global]));
    assert_eq!(node(page, "X").settings, settings([both(Of::Element, "gateway")]));
    let parts = [both(Of::Element, "sub"), both(Of::Lanes, "lanes"), both(Of::Loop, "again")];
    assert_eq!(node(page, "S").settings, settings(parts));
    assert_eq!(said(&drawing), kept());
}

/// The place of a definition is among those that stand in the event.
#[test]
fn an_event_holds_those_of_each_definition_with_its_place_and_its_kind() {
    let definitions =
        [marked("messageEventDefinition", "", "first", ""), "<timerEventDefinition/>".to_owned(), marked("signalEventDefinition", "", "third", "")];
    let drawing = read(&process(&marked("intermediateCatchEvent", r#"id="E""#, "event", &definitions.concat())));
    let parts = [
        both(Of::Element, "event"),
        both(Of::Definition { n: 1, kind: Trigger::Message }, "first"),
        both(Of::Definition { n: 3, kind: Trigger::Signal }, "third"),
    ];
    assert_eq!(node(only(&drawing), "E").settings, settings(parts));
    assert_eq!(said(&drawing), kept());
}

#[test]
fn a_data_shape_holds_those_of_its_object_or_store_and_of_its_state() {
    let body = [
        marked("dataObject", r#"id="O""#, "object", ""),
        marked("dataObjectReference", r#"id="D" dataObjectRef="O""#, "reference", &marked("dataState", r#"name="paid""#, "state", "")),
        format!(r#"<dataObject id="O2">{}</dataObject>"#, marked("dataState", r#"name="open""#, "their state", "")),
        r#"<dataObjectReference id="D2" dataObjectRef="O2"/>"#.to_owned(),
        marked("dataStoreReference", r#"id="S" dataStoreRef="Db""#, "store reference", ""),
        format!("<ioSpecification>{}</ioSpecification>", marked("dataInput", r#"id="In""#, "input", "")),
    ];
    let model = format!("{}<process id=\"P\">{}</process>", marked("dataStore", r#"id="Db""#, "store", ""), body.concat());
    let figures = ["D", "D2", "S", "In"].map(shape).concat();
    let drawing = read(&file(&format!("{model}{}", diagram("P", &figures))));
    let page = only(&drawing);
    let parts = [both(Of::Element, "reference"), both(Of::Behind, "object"), both(Of::State, "state")];
    assert_eq!(node(page, "D").settings, settings(parts));
    assert_eq!(node(page, "D2").settings, settings([both(Of::State, "their state")]), "the state that the shape shows is the object's");
    assert_eq!(node(page, "S").settings, settings([both(Of::Element, "store reference"), both(Of::Behind, "store")]));
    assert_eq!(node(page, "In").settings, settings([both(Of::Element, "input")]));
    assert_eq!(said(&drawing), kept());
}

/// Two references to one object, both drawn, each hold what stands on it.
#[test]
fn the_shapes_of_one_object_each_hold_its_settings() {
    let references = r#"<dataObjectReference id="D1" dataObjectRef="O"/><dataObjectReference id="D2" dataObjectRef="O"/>"#;
    let drawing = read(&process(&format!("{}{references}", marked("dataObject", r#"id="O""#, "object", ""))));
    for id in ["D1", "D2"] {
        assert_eq!(node(only(&drawing), id).settings, settings([both(Of::Behind, "object")]), "{id}");
    }
}

#[test]
fn a_message_an_annotation_and_a_group_hold_their_own_and_a_group_those_of_its_category_value() {
    let body = [marked("textAnnotation", r#"id="N""#, "note", "<text>Look</text>"), marked("group", r#"id="Gr" categoryValueRef="V""#, "group", "")];
    let category = format!(r#"<category id="Ca" name="Risk">{}</category>"#, marked("categoryValue", r#"id="V" value="high""#, "value", ""));
    let message = marked("message", r#"id="M" name="Bill""#, "message", "");
    let figures = ["N", "Gr", "M"].map(shape).concat();
    let drawing = read(&file(&format!("{category}{message}<process id=\"P\">{}</process>{}", body.concat(), diagram("P", &figures))));
    let page = only(&drawing);
    assert_eq!(node(page, "N").settings, settings([both(Of::Element, "note")]));
    assert_eq!(node(page, "Gr").settings, settings([both(Of::Element, "group"), both(Of::Behind, "value")]));
    assert_eq!(node(page, "M").settings, settings([both(Of::Element, "message")]));
    assert_eq!(said(&drawing), kept());
}

#[test]
fn a_connector_holds_those_of_its_element_its_condition_and_its_edge() {
    let association = |name: &str, id: &str, ends: &str, word: &str| marked(name, &format!(r#"id="{id}""#), word, ends);
    let data = association("dataInputAssociation", "I", "<sourceRef>D</sourceRef>", "data");
    let condition = marked("conditionExpression", "", "condition", "");
    let body = [
        format!(r#"<task id="T"/><task id="U">{data}</task><textAnnotation id="N"/><dataObjectReference id="D"/>"#),
        marked("sequenceFlow", r#"id="F" sourceRef="T" targetRef="U""#, "flow", &condition),
        marked("association", r#"id="As" sourceRef="T" targetRef="N""#, "association", ""),
    ];
    let [more, inside] = marks("edge");
    let edge = edge_with("F", &more, &format!("{inside}{}", label("edge name")));
    let figures = [["T", "U", "N", "D"].map(shape).concat(), edge, edge_with("As", "", ""), edge_with("I", "", "")].concat();
    let drawing = read(&drawn(&body.concat(), &figures));
    let page = only(&drawing);
    let parts = [both(Of::Element, "flow"), both(Of::Condition, "condition"), both(Of::Shape, "edge"), both(Of::Label, "edge name")];
    assert_eq!(link(page, "F").settings, settings(parts));
    assert_eq!(link(page, "As").settings, settings([both(Of::Element, "association")]));
    assert_eq!(link(page, "I").settings, settings([both(Of::Element, "data")]));
    assert_eq!(said(&drawing), kept());
}

/// The envelope on a message flow is the shape of the message, so it holds the message's settings.
#[test]
fn a_message_flow_holds_its_own_and_its_envelope_those_of_the_message() {
    let model = [
        marked("message", r#"id="M" name="Bill""#, "message", ""),
        format!(
            r#"<collaboration id="Co"><participant id="A"/><participant id="B"/>{}</collaboration>"#,
            marked("messageFlow", r#"id="F" sourceRef="A" targetRef="B" messageRef="M""#, "flow", "")
        ),
    ]
    .concat();
    let read = |more: &str| read(&file(&format!("{model}{}", diagram("Co", &[shape("A"), shape("B"), edge_with("F", more, "")].concat()))));
    let drawing = read(r#"messageVisibleKind="initiating""#);
    let found = link(only(&drawing), "F");
    assert_eq!(found.settings, settings([both(Of::Element, "flow")]));
    assert_eq!(found.envelope.as_ref().map(|envelope| &envelope.settings), Some(&settings([both(Of::Element, "message")])));
    assert_eq!(said(&drawing), kept());
    // Without an envelope the message is a root element that the flow names, whole with what stands on it.
    let drawing = read("");
    assert_eq!((said(&drawing), drawing.roots.len()), (kept(), 1));
}

/// A model with data on the flow F between T and U, and a diagram of it for each of `names`. The two associations have the ends that the writer gives them at the tasks.
fn data_on_a_flow(names: &[&str]) -> String {
    let out = marked("dataOutputAssociation", r#"id="Ao""#, "out", "<sourceRef>Ao_port</sourceRef><targetRef>D</targetRef>");
    let into = marked("dataInputAssociation", r#"id="Ai""#, "into", "<sourceRef>D</sourceRef><targetRef>Ai_port</targetRef>");
    let model = format!(
        r#"<process id="P"><task id="T">{out}</task><task id="U">{into}</task><dataObjectReference id="D"/><sequenceFlow id="F" sourceRef="T" targetRef="U"/></process>"#
    );
    let figure = |id: &str, name: &str| shape(id).replace(&format!("{id}_1"), &format!("{id}_{name}"));
    let page = |name: &&str| {
        let shapes = ["T", "U", "D"].map(|id| figure(id, name)).concat();
        let flow = edge_with("F", "", "").replace("F_1", &format!("F_{name}"));
        let line = format!(
            r#"<d:BPMNEdge id="line_{name}_di" sourceElement="D_{name}" targetElement="F_{name}" acme:at="line {name}"><i:waypoint x="0" y="0"/><i:waypoint x="9" y="9"/></d:BPMNEdge>"#
        );
        format!(r#"<d:BPMNDiagram id="Dia_{name}"><d:BPMNPlane bpmnElement="P">{shapes}{flow}{line}</d:BPMNPlane></d:BPMNDiagram>"#)
    };
    file(&format!("{model}{}", names.iter().map(page).collect::<String>()))
}

/// The line has no element, and stands for two data associations. It stands for them on each page.
#[test]
fn data_on_a_flow_holds_those_of_the_two_associations_it_stands_for() {
    let drawing = read(&data_on_a_flow(&["a", "b"]));
    assert_eq!(drawing.pages.len(), 2);
    for (page, name) in drawing.pages.iter().zip(["a", "b"]) {
        let parts = [both(Of::Output, "out"), both(Of::Input, "into"), attribute(Of::Shape, &format!("line {name}"))];
        assert_eq!(link(page, &format!("line_{name}")).settings, settings(parts), "{name}");
    }
    assert_eq!(said(&drawing), kept());
}

#[test]
fn each_shape_of_an_element_that_two_diagrams_show_holds_its_settings() {
    let model = [
        marked("task", r#"id="T""#, "task", ""),
        r#"<task id="U"/>"#.to_owned(),
        marked("sequenceFlow", r#"id="F" sourceRef="T" targetRef="U""#, "flow", ""),
    ]
    .concat();
    let page = |name: &str| {
        let at = |word: &str| format!(r#"acme:at="{word} {name}""#);
        let figures = [shape_with("T", &at("box"), ""), shape("U"), edge_with("F", &at("path"), "")];
        diagram("P", &figures.concat()).replace("_1\"", &format!("_{name}\"")).replace("\"Dia\"", &format!("\"Dia_{name}\""))
    };
    let drawing = read(&file(&format!("{}{}{}", marked("process", r#"id="P""#, "process", &model), page("a"), page("b"))));
    assert_eq!(drawing.pages.len(), 2);
    for (page, name) in drawing.pages.iter().zip(["a", "b"]) {
        assert_eq!(page.settings, settings([both(Of::Process, "process")]), "{name}");
        assert_eq!(node(page, "T").settings, settings([both(Of::Element, "task"), attribute(Of::Shape, &format!("box {name}"))]));
        assert_eq!(link(page, "F").settings, settings([both(Of::Element, "flow"), attribute(Of::Shape, &format!("path {name}"))]));
    }
    assert_eq!(said(&drawing), kept());
}

/// A file with no diagram, which DiaCraft lays out, gives its settings to the same things.
#[test]
fn a_file_without_a_diagram_gives_its_settings_too() {
    let steps = [
        marked("task", r#"id="T""#, "task", ""),
        marked("task", r#"id="U""#, "other", ""),
        marked("sequenceFlow", r#"id="F" sourceRef="T" targetRef="U""#, "flow", ""),
    ];
    let lanes = marked("laneSet", "", "lanes", &marked("lane", r#"id="L""#, "lane", ""));
    let model = [
        marked("collaboration", r#"id="Co""#, "collaboration", &marked("participant", r#"id="A" processRef="P""#, "participant", "")),
        marked("process", r#"id="P""#, "process", &format!("{lanes}{}", steps.concat())),
        marked("process", r#"id="Q""#, "alone", &marked("task", r#"id="V""#, "last", "")),
    ];
    let drawing = read(&file(&model.concat()));
    let page = only(&drawing);
    assert_eq!(page.settings, settings([both(Of::Collaboration, "collaboration"), both(Of::Process, "alone")]));
    let parts = [both(Of::Element, "participant"), both(Of::Process, "process"), both(Of::Lanes, "lanes")];
    assert_eq!((page.pools.len(), &page.pools[0].settings), (1, &settings(parts)));
    assert_eq!(page.pools[0].lanes[0].settings, settings([both(Of::Element, "lane")]));
    for (id, word) in [("T", "task"), ("U", "other"), ("V", "last")] {
        assert_eq!(node(page, id).settings, settings([both(Of::Element, word)]));
    }
    assert_eq!(link(page, "F").settings, settings([both(Of::Element, "flow")]));
    assert_eq!(said(&drawing), kept());
}
