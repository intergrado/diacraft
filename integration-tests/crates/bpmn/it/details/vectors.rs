//! The reading half of the vectors, and of the edge cases.

use diacraft_bpmn::model::{Of, Trigger};
use diacraft_bpmn::notes::class;

use super::{BY, beside, details, diagram, file, kept, link, named, names, node, noted, only, process, read, roots, told};

const XSI: &str = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;

/// As the page has it, but for the places of the shapes.
const ORDER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:pay="http://example.com/pay" xmlns:ty="http://example.com/types" id="Defs" targetNamespace="http://example.com/pay" expressionLanguage="http://www.w3.org/TR/xpath20/">
  <bpmn:import namespace="http://example.com/types" location="types.xsd" importType="http://www.w3.org/2001/XMLSchema"/>
  <bpmn:itemDefinition id="Item" structureRef="ty:Order"/>
  <bpmn:message id="Msg" name="Order paid" itemRef="pay:Item"/>
  <bpmn:process id="Proc" name="Ship an order" isExecutable="true">
    <bpmn:startEvent id="S" name="Paid">
      <bpmn:outgoing>F1</bpmn:outgoing>
      <bpmn:messageEventDefinition messageRef="pay:Msg"/>
    </bpmn:startEvent>
    <bpmn:exclusiveGateway id="G" gatewayDirection="Diverging" default="F3">
      <bpmn:incoming>F1</bpmn:incoming>
      <bpmn:outgoing>F2</bpmn:outgoing>
      <bpmn:outgoing>F3</bpmn:outgoing>
    </bpmn:exclusiveGateway>
    <bpmn:intermediateCatchEvent id="W" name="Wait">
      <bpmn:incoming>F2</bpmn:incoming>
      <bpmn:outgoing>F4</bpmn:outgoing>
      <bpmn:timerEventDefinition>
        <bpmn:timeDate xsi:type="bpmn:tFormalExpression">2027-03-01T08:00:00Z</bpmn:timeDate>
      </bpmn:timerEventDefinition>
    </bpmn:intermediateCatchEvent>
    <bpmn:serviceTask id="T" name="Ship" implementation="http://example.com/ship">
      <bpmn:incoming>F3</bpmn:incoming>
      <bpmn:incoming>F4</bpmn:incoming>
    </bpmn:serviceTask>
    <bpmn:sequenceFlow id="F1" sourceRef="S" targetRef="G"/>
    <bpmn:sequenceFlow id="F2" sourceRef="G" targetRef="W">
      <bpmn:conditionExpression xsi:type="bpmn:tFormalExpression" evaluatesToTypeRef="ty:Flag">total &gt; 100</bpmn:conditionExpression>
    </bpmn:sequenceFlow>
    <bpmn:sequenceFlow id="F3" sourceRef="G" targetRef="T"/>
    <bpmn:sequenceFlow id="F4" sourceRef="W" targetRef="T"/>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="Dia">
    <bpmndi:BPMNPlane id="Pla" bpmnElement="Proc">
      <bpmndi:BPMNShape id="S_1" bpmnElement="S"><dc:Bounds x="100" y="122" width="36" height="36"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="G_1" bpmnElement="G" isMarkerVisible="true"><dc:Bounds x="190" y="115" width="50" height="50"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="W_1" bpmnElement="W"><dc:Bounds x="290" y="22" width="36" height="36"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="T_1" bpmnElement="T"><dc:Bounds x="380" y="100" width="100" height="80"/></bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="F1_1" bpmnElement="F1"><di:waypoint x="136" y="140"/><di:waypoint x="190" y="140"/></bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="F2_1" bpmnElement="F2"><di:waypoint x="215" y="115"/><di:waypoint x="215" y="40"/><di:waypoint x="290" y="40"/></bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="F3_1" bpmnElement="F3"><di:waypoint x="240" y="140"/><di:waypoint x="380" y="140"/></bpmndi:BPMNEdge>
      <bpmndi:BPMNEdge id="F4_1" bpmnElement="F4"><di:waypoint x="326" y="40"/><di:waypoint x="430" y="40"/><di:waypoint x="430" y="100"/></bpmndi:BPMNEdge>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>"#;

#[test]
fn bpmndet_v1_what_the_file_says_beside_its_shapes_is_on_what_shows_it() {
    let drawing = read(ORDER);
    assert_eq!((kept(&drawing), told(&drawing), drawing.passed_over), (11, vec![class::IMPORT_IGNORED, class::DETAILS_KEPT], 0));
    let import = r#"namespace="http://example.com/types" location="types.xsd" importType="http://www.w3.org/2001/XMLSchema""#;
    assert_eq!(
        details(&drawing.settings, Of::Element),
        format!(r#"<details expressionLanguage="http://www.w3.org/TR/xpath20/"><bpmn:import {BY} {import}/></details>"#)
    );
    assert_eq!((beside(&drawing.settings, Of::Element), named(&drawing.settings)), ((Some("definitions"), None), Vec::new()));
    let page = &only(&drawing).settings;
    assert_eq!(details(page, Of::Process), r#"<details name="Ship an order" isExecutable="true"/>"#);
    assert_eq!((beside(page, Of::Process), page.parts.len()), ((None, Some("")), 1), "the diagram has no name");
    let start = &node(&drawing, "S").settings;
    let message = Of::Definition { n: 1, kind: Trigger::Message };
    assert_eq!((details(start, message), named(start)), (r#"<details messageRef="Msg"/>"#.to_owned(), vec![("Msg", 1)]));
    let gateway = &node(&drawing, "G").settings;
    assert_eq!(details(gateway, Of::Element), r#"<details gatewayDirection="Diverging"/>"#);
    let date = r#"xsi:type="bpmn:tFormalExpression">2027-03-01T08:00:00Z</bpmn:timeDate>"#;
    assert_eq!(
        details(&node(&drawing, "W").settings, Of::Definition { n: 1, kind: Trigger::Timer }),
        format!("<details><bpmn:timeDate {BY} {XSI} {date}</details>")
    );
    let task = &node(&drawing, "T").settings;
    assert_eq!(details(task, Of::Element), r#"<details implementation="http://example.com/ship"/>"#);
    assert_eq!([beside(gateway, Of::Element), beside(task, Of::Element)], [(Some("exclusiveGateway"), None), (Some("serviceTask"), None)]);
    let flow = link(&drawing, "F2");
    assert_eq!(details(&flow.settings, Of::Condition), r#"<details xmlns:ty="http://example.com/types" evaluatesToTypeRef="ty:Flag"/>"#);
    assert_eq!(flow.condition.as_ref().unwrap().text.as_ref(), "total > 100");
    let [item, message] = drawing.roots.as_slice() else { panic!("{:?}", roots(&drawing)) };
    assert_eq!(roots(&drawing), [("Item", false), ("Msg", false)]);
    assert_eq!(
        details(&item.settings, Of::Root),
        format!(r#"<details><bpmn:itemDefinition {BY} xmlns:ty="http://example.com/types" id="Item" structureRef="ty:Order"/></details>"#)
    );
    assert_eq!(details(&message.settings, Of::Root), format!(r#"<details><bpmn:message {BY} id="Msg" name="Order paid" itemRef="Item"/></details>"#));
    assert_eq!((named(&item.settings), named(&message.settings)), (Vec::new(), vec![("Item", 0)]));
}

/// The file, with the process holding `property`.
fn data(property: &str) -> String {
    let body = format!(
        r#"<itemDefinition id="Num" structureRef="xsd:int"/><process id="p" isExecutable="false">{property}
        <dataObject id="Var" name="limit" itemSubjectRef="Num"/><dataObject id="Obj"/><dataObjectReference id="D" name="Order" dataObjectRef="Obj"/>
        <userTask id="T" name="Check"><ioSpecification id="Io">
        <dataInput id="In1" name="order" itemSubjectRef="Num"/><dataInput id="In2" name="limit"/><dataOutput id="Out1" name="ok"/>
        <inputSet><dataInputRefs>In1</dataInputRefs><dataInputRefs>In2</dataInputRefs></inputSet><outputSet><dataOutputRefs>Out1</dataOutputRefs></outputSet>
        </ioSpecification>
        <dataInputAssociation id="A1"><sourceRef>D</sourceRef><targetRef>In1</targetRef><transformation>upper(.)</transformation></dataInputAssociation>
        <dataInputAssociation id="A2"><sourceRef>Var</sourceRef><targetRef>In2</targetRef></dataInputAssociation>
        <dataOutputAssociation id="A3"><sourceRef>Out1</sourceRef><targetRef>Total</targetRef></dataOutputAssociation>
        </userTask><userTask id="U" name="Send"/></process>"#
    );
    let edge = r#"<d:BPMNEdge id="E" bpmnElement="A1"><i:waypoint x="136" y="60"/><i:waypoint x="230" y="100"/></d:BPMNEdge></d:BPMNPlane>"#;
    file(&format!("{body}{}", diagram("", "p", &["D", "T", "U"]).replace("</d:BPMNPlane>", edge)))
}

#[test]
fn bpmndet_v8_data_that_no_line_shows_is_the_activitys_and_the_rest_the_lines() {
    let drawing = read(&data(r#"<property id="Total" name="total" itemSubjectRef="Num"/>"#));
    assert_eq!((kept(&drawing), told(&drawing), drawing.passed_over), (9, vec![class::DETAILS_KEPT], 0));
    let page = &only(&drawing).settings;
    let typed = |element: &str, id: &str, name: &str| format!(r#"<bpmn:{element} {BY} id="{id}" name="{name}" itemSubjectRef="Num"/>"#);
    let expected = format!("<details>{}{}</details>", typed("property", "Total", "total"), typed("dataObject", "Var", "limit"));
    assert_eq!((details(page, Of::Process), named(page)), (expected, vec![("Num", 0)]));
    let task = &node(&drawing, "T").settings;
    assert_eq!(names(task, Of::Element), ["ioSpecification", "dataInputAssociation", "dataOutputAssociation"]);
    let inside = details(task, Of::Element);
    let input = r#"<bpmn:dataInput id="In1" name="order" itemSubjectRef="Num"/><bpmn:dataInput id="In2" name="limit"/>"#;
    for piece in [
        input,
        r#"id="A2"><bpmn:sourceRef>Var</bpmn:sourceRef><bpmn:targetRef>In2</bpmn:targetRef>"#,
        r#"id="A3"><bpmn:sourceRef>Out1</bpmn:sourceRef><bpmn:targetRef>Total</bpmn:targetRef>"#,
    ] {
        assert!(inside.contains(piece), "{piece} in {inside}");
    }
    assert!(!inside.contains("A1"), "a line shows it: {inside}");
    assert_eq!(named(task), [("Num", 0)]);
    let line = &link(&drawing, "A1").settings;
    assert_eq!(names(line, Of::Element), ["sourceRef", "targetRef", "transformation"]);
    assert_eq!(beside(line, Of::Element), (Some("dataInputAssociation"), None));
    for id in ["D", "U"] {
        assert!(node(&drawing, id).settings.parts.is_empty(), "{id}");
    }
}

/// The last line: a data association whose target is not in the file cannot stand without it.
#[test]
fn bpmndet_v8_an_association_that_leads_nowhere_is_left_out() {
    let drawing = read(&data(""));
    assert_eq!(noted(&drawing, class::DETAILS_LEFT_OUT), (1, vec!["A3: targetRef"]));
    assert_eq!(names(&node(&drawing, "T").settings, Of::Element), ["ioSpecification", "dataInputAssociation"]);
    assert_eq!(noted(&drawing, class::NOT_DEPICTED), (0, Vec::new()));
}

/// Each line in a file of its own.
#[test]
fn bpmndet_v14_a_closed_reference_names_an_element_and_an_open_one_is_a_word() {
    let task = |more: &str| read(&process(&format!(r#"<sendTask id="T" {more}/>"#)));
    let drawing = task(r#"messageRef="Nope""#);
    assert_eq!((noted(&drawing, class::DETAILS_LEFT_OUT), kept(&drawing)), ((1, vec!["T: messageRef"]), 0));
    assert!(node(&drawing, "T").settings.parts.is_empty());
    let drawing = task(r#"messageRef="o:Msg""#);
    assert_eq!(details(&node(&drawing, "T").settings, Of::Element), r#"<details xmlns:o="urn:other" messageRef="o:Msg"/>"#);
    let drawing = read(&process(r#"<callActivity id="T" calledElement="Elsewhere"/>"#));
    assert_eq!(details(&node(&drawing, "T").settings, Of::Element), r#"<details calledElement="Elsewhere"/>"#);
    assert_eq!((told(&drawing), kept(&drawing), drawing.calls_elsewhere), (vec![class::DETAILS_KEPT], 1, 1));
    let drawing = read(&file(r#"<itemDefinition id="i" structureRef="Order"/><process id="p"><task id="T"/></process>"#));
    let expected = format!(r#"<details><bpmn:itemDefinition {BY} id="i" structureRef="Order"/></details>"#);
    assert_eq!((details(&drawing.roots[0].settings, Of::Root), told(&drawing)), (expected, vec![class::DETAILS_KEPT]));
}

/// The last line: each activity that calls a global task holds what stands on that, with the id by which they name it.
#[test]
fn bpmndet_v14_a_global_task_is_held_by_each_activity_that_calls_it() {
    let ports =
        r#"<ioSpecification><dataInput id="i" name="in"/><inputSet><dataInputRefs>i</dataInputRefs></inputSet><outputSet/></ioSpecification>"#;
    let calls =
        r#"<process id="p"><callActivity id="A" name="Check" calledElement="t:G"/><callActivity id="B" name="Look" calledElement="G"/></process>"#;
    let drawing = read(&file(&format!(r#"<globalUserTask id="G" name="Check">{ports}</globalUserTask>{calls}"#)));
    let held = |id: &str| {
        let settings = &node(&drawing, id).settings;
        assert_eq!(names(settings, Of::Element), ["calledElement"], "{id}");
        (names(settings, Of::Behind), beside(settings, Of::Behind))
    };
    let words = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
    assert_eq!(held("A"), (words(&["id", "ioSpecification"]), (Some("globalUserTask"), None)), "the activity has the name of the task");
    assert_eq!(held("B"), (words(&["id", "name", "ioSpecification"]), (Some("globalUserTask"), Some("Look"))));
}

/// A call that leads to a page says by that what it calls.
#[test]
fn a_call_of_a_process_that_another_page_shows_has_no_detail() {
    let model = r#"<process id="p"><callActivity id="A" calledElement="q"/></process><process id="q"><task id="T"/></process>"#;
    let both = format!("{}{}", diagram("One", "p", &["A"]), diagram("Two", "q", &["T"]));
    let drawing = read(&file(&format!("{model}{both}")));
    assert!(node(&drawing, "A").settings.parts.is_empty());
    let drawing = read(&file(&format!("{model}{}", diagram("One", "p", &["A"]))));
    assert_eq!(details(&node(&drawing, "A").settings, Of::Element), r#"<details calledElement="q"/>"#);
}

/// A name that the file gives twice is kept beside what the drawing gives, and not at all when that is the same.
#[test]
fn bpmndet_v11_a_name_is_kept_beside_what_the_drawing_gives_for_it() {
    let model = r#"<process id="p" name="Ship an order"><intermediateCatchEvent id="E" name="To B"><linkEventDefinition name="B"/></intermediateCatchEvent>
        <intermediateCatchEvent id="F" name="C"><linkEventDefinition name="C"/></intermediateCatchEvent></process>"#;
    let drawing = read(&file(&format!("{model}{}", diagram("Overview", "p", &["E", "F"]))));
    assert_eq!(beside(&only(&drawing).settings, Of::Process), (None, Some("Overview")));
    let of = Of::Definition { n: 1, kind: Trigger::Link };
    let event = &node(&drawing, "E").settings;
    assert_eq!((details(event, of), beside(event, of)), (r#"<details name="B"/>"#.to_owned(), (None, Some("To B"))));
    assert!(node(&drawing, "F").settings.parts.is_empty());
    let drawing = read(&file(&format!("{model}{}", diagram("Ship an order", "p", &["E", "F"]))));
    assert!(only(&drawing).settings.parts.is_empty());
}

/// A data object is called after its reference, and a store too. The mark of a pool stands for 2.
#[test]
fn bpmndet_v11_what_stands_behind_a_shape_has_its_name_beside_that_of_the_shape() {
    let model = r#"<dataStore id="s" name="Stock"/><process id="p"><dataObject id="o" name="Order"/><dataObjectReference id="O" name="Order" dataObjectRef="o"/>
        <dataStoreReference id="S" name="Stock" dataStoreRef="s"/><dataStoreReference id="Z" name="Goods" dataStoreRef="s"/></process>
        <collaboration id="c"><participant id="Q"><participantMultiplicity minimum="2" maximum="5"/></participant></collaboration>"#;
    let drawing = read(&file(model));
    let behind = |id: &str| {
        let settings = &node(&drawing, id).settings;
        (details(settings, Of::Behind), beside(settings, Of::Behind))
    };
    assert_eq!(behind("O"), (r#"<details name="Order"/>"#.to_owned(), (Some("dataObject"), Some("Order"))));
    assert_eq!(behind("S"), (String::new(), (None, None)));
    assert_eq!(behind("Z"), (r#"<details name="Stock"/>"#.to_owned(), (Some("dataStore"), Some("Goods"))));
    let pool = &only(&drawing).pools[0].settings;
    assert_eq!(details(pool, Of::Multiplicity), r#"<details minimum="2" maximum="5"/>"#);
    assert_eq!(beside(pool, Of::Multiplicity), (None, Some("2")));
}

/// A condition that the file does not call formal says so, for the writer calls each one that by itself.
#[test]
fn bpmndet_v11_a_condition_of_no_type_says_that_it_is_not_formal() {
    let flow = |more: &str, text: &str| {
        let condition = format!("<conditionExpression {more}>{text}</conditionExpression>");
        let drawing =
            read(&process(&format!(r#"<task id="A"/><task id="B"/><sequenceFlow id="F" sourceRef="A" targetRef="B">{condition}</sequenceFlow>"#)));
        details(&link(&drawing, "F").settings, Of::Condition)
    };
    assert_eq!(flow("", "ask the boss"), format!(r#"<details {BY} {XSI} xsi:type="bpmn:tExpression"/>"#));
    assert_eq!(flow(r#"xsi:type="tFormalExpression""#, "x > 1"), "");
    assert_eq!(flow(r#"language="urn:words""#, "x > 1"), "", "only a formal one names a language");
    assert_eq!(flow("", " "), "", "an empty one says nothing");
}

/// Another file that the model names is counted, and no word says where it is.
#[test]
fn bpmndet_v19_the_note_of_an_import_does_not_say_where_the_file_is() {
    let import = r#"<import importType="urn:x" location="http://example.invalid/x.xsd?key=s3cret" namespace="urn:x"/>"#;
    let drawing = read(&process("<task id=\"A\"/>").replacen("<process", &format!("{import}<process"), 1));
    let noted = drawing.notes.get(class::IMPORT_IGNORED).unwrap();
    assert_eq!((noted.count, noted.cases.len()), (1, 0), "{noted:?}");
    assert!(details(&drawing.settings, Of::Element).contains("key=s3cret"), "the detail is there");
}

/// A note on a condition is a detail and no part of what the condition says, or it would come into the text with every save.
#[test]
fn a_note_on_a_condition_is_no_part_of_its_text() {
    for (held, says) in
        [("<documentation>why</documentation>x &gt; <b>1</b>", "x > 1"), ("<documentation>why</documentation>", ""), (" <documentation/> ", "")]
    {
        let condition = format!(r#"<conditionExpression xsi:type="tFormalExpression" language="urn:words">{held}</conditionExpression>"#);
        let drawing =
            read(&process(&format!(r#"<task id="A"/><task id="B"/><sequenceFlow id="F" sourceRef="A" targetRef="B">{condition}</sequenceFlow>"#)));
        let flow = link(&drawing, "F");
        assert_eq!(flow.condition.as_ref().map(|condition| condition.text.as_ref()), Some(says), "{held}");
        assert_eq!(details(&flow.settings, Of::Condition).contains(">why</bpmn:documentation>"), held.contains("why"), "{held}");
    }
}

/// Notes in a richer form are kept whole beside their plain text, which is cut.
#[test]
fn bpmndet_e8_notes_in_html_are_whole_though_their_plain_text_is_cut() {
    let long = "x".repeat(40_000);
    let notes =
        format!(r#"<documentation id="Doc" textFormat="text/html"><p xmlns="http://www.w3.org/1999/xhtml">{long} <b>first</b></p></documentation>"#);
    let drawing = read(&process(&format!(r#"<task id="T">{notes}</task>"#)));
    let task = node(&drawing, "T");
    assert!(task.label.documentation.chars().count() < 40_000);
    let expected = format!(
        r#"<details><bpmn:documentation {BY} id="Doc" textFormat="text/html"><p xmlns="http://www.w3.org/1999/xhtml">{long} <b>first</b></p></bpmn:documentation></details>"#
    );
    assert!(details(&task.settings, Of::Element) == expected);
    assert_eq!((told(&drawing), kept(&drawing)), (vec![class::TEXT_CUT, class::DETAILS_KEPT], 1));
    let two = "<documentation>One</documentation><documentation>Two</documentation>";
    let drawing = read(&process(&format!(r#"<task id="T">{two}</task>"#)));
    assert_eq!((names(&node(&drawing, "T").settings, Of::Element).len(), kept(&drawing)), (2, 2));
}

/// Of a data association with several sources one is drawn, and all of them are its details.
#[test]
fn bpmndet_e7_every_source_of_a_data_association_is_a_detail_of_its_line() {
    let body = r#"<dataObjectReference id="A"/><dataObjectReference id="B"/><task id="T"><ioSpecification><dataInput id="i"/>
        <inputSet><dataInputRefs>i</dataInputRefs></inputSet><outputSet/></ioSpecification>
        <dataInputAssociation id="L"><sourceRef>A</sourceRef><sourceRef>B</sourceRef><targetRef>i</targetRef></dataInputAssociation></task>"#;
    let drawing = read(&process(body));
    assert_eq!(names(&link(&drawing, "L").settings, Of::Element), ["sourceRef", "sourceRef", "targetRef"]);
    assert_eq!(noted(&drawing, class::DATA_ASSOCIATION_EXTRA_SOURCES), (1, vec!["L"]));
}
