//! The reading half of the test vectors. Stand with what they are about.

use diacraft_bpmn::ErrorKind;
use diacraft_bpmn::model::{LinkKind, Look, Of, Settings, Trigger};
use diacraft_bpmn::notes::class;
use diacraft_container::xml::Node;

use super::{
    ACME, BETA, BY, diagram, drawn, edge_with, file, file_with, link, node, only, part, process, read, said, settings, shape, shape_with, try_read,
};

/// The file.
const V1: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:acme="urn:example:acme" xmlns:beta="urn:example:beta" id="Defs" targetNamespace="http://example.com/pay" acme:platform="Engine 8">
  <bpmn:process id="Proc" acme:history="30">
    <bpmn:extensionElements><acme:start by="web"/></bpmn:extensionElements>
    <bpmn:startEvent id="S"/>
    <bpmn:serviceTask id="T" name="Pay" acme:topic="pay">
      <bpmn:extensionElements>
        <acme:inputs>
          <acme:input name="token">s3cret</acme:input>
          <!-- set by the team -->
          <acme:input name="rule"><![CDATA[a < b && c]]></acme:input>
        </acme:inputs>
        <beta:note xml:space="preserve">  two  </beta:note>
        <acme:retry times="3"/>
      </bpmn:extensionElements>
      <bpmn:multiInstanceLoopCharacteristics acme:collection="orders"/>
    </bpmn:serviceTask>
    <bpmn:sequenceFlow id="F" sourceRef="S" targetRef="T">
      <bpmn:extensionElements><acme:listener event="take"/></bpmn:extensionElements>
    </bpmn:sequenceFlow>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="Dia">
    <bpmndi:BPMNPlane id="Pla" bpmnElement="Proc">
      <bpmndi:BPMNShape id="S_1" bpmnElement="S"><dc:Bounds x="100" y="100" width="36" height="36"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="T_1" bpmnElement="T" beta:tint="#abc"><dc:Bounds x="200" y="78" width="100" height="80"/></bpmndi:BPMNShape>
      <bpmndi:BPMNEdge id="F_1" bpmnElement="F">
        <di:extension><beta:route kind="hand"/></di:extension>
        <di:waypoint x="136" y="118"/>
        <di:waypoint x="200" y="118"/>
      </bpmndi:BPMNEdge>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>"##;

/// The declaration that a setting of the second program carries.
const BY_BETA: &str = r#"xmlns:beta="urn:example:beta""#;

#[test]
fn v1_each_setting_is_held_by_what_it_stands_on() {
    let drawing = read(V1);
    let page = only(&drawing);
    assert_eq!(drawing.settings, settings([part(Of::Element, &format!(r#"{BY} acme:platform="Engine 8""#), "")]));
    let start = format!(r#"<acme:start {BY} by="web"/>"#);
    assert_eq!(page.settings, settings([part(Of::Process, &format!(r#"{BY} acme:history="30""#), &start)]));
    assert_eq!(node(page, "S").settings, Settings::default());
    let inputs = r#"
          <acme:input name="token">s3cret</acme:input>
          <!-- set by the team -->
          <acme:input name="rule"><![CDATA[a < b && c]]></acme:input>
        "#;
    let content = [
        format!("<acme:inputs {BY}>{inputs}</acme:inputs>"),
        format!(r#"<beta:note {BY_BETA} xml:space="preserve">  two  </beta:note>"#),
        format!(r#"<acme:retry {BY} times="3"/>"#),
    ];
    let parts = [
        part(Of::Element, &format!(r#"{BY} acme:topic="pay""#), &content.concat()),
        part(Of::Loop, &format!(r#"{BY} acme:collection="orders""#), ""),
        part(Of::Shape, &format!(r##"{BY_BETA} beta:tint="#abc""##), ""),
    ];
    assert_eq!(node(page, "T").settings, settings(parts));
    let parts = [
        part(Of::Element, "", &format!(r#"<acme:listener {BY} event="take"/>"#)),
        part(Of::Shape, "", &format!(r#"<beta:route {BY_BETA} kind="hand"/>"#)),
    ];
    assert_eq!(link(page, "F").settings, settings(parts));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 2, vec![ACME, BETA])]);
}

/// No note and no refusal says a value, a text or an element's name of a setting.
#[test]
fn nothing_that_is_said_holds_a_word_of_a_setting() {
    let words = ["s3cret", "token", "acme:", "beta:", "retry", "Engine 8", "orders"];
    let shown = |text: &str| words.iter().filter(|word| text.contains(**word)).count();
    let hidden = V1.replace(r#"<bpmndi:BPMNShape id="T_1" bpmnElement="T""#, r#"<bpmndi:BPMNShape id="T_1" bpmnElement="S""#);
    let large = V1.replace("s3cret", &"s3cret".repeat(200_000));
    for text in [V1.to_owned(), hidden, large] {
        let notes = format!("{:?}", read(&text).notes);
        assert_eq!(shown(&notes), 0, "{notes}");
    }
    let refused = [
        V1.replace("s3cret", "s3cret<"),
        V1.replace("s3cret", "s3cret&token;"),
        V1.replace("s3cret", &format!("{}s3cret{}", "<bpmn:x>".repeat(130), "</bpmn:x>".repeat(130))),
    ];
    for text in refused {
        let error = try_read(&text).map(drop).unwrap_err();
        assert_eq!(shown(&format!("{error} {error:?}")), 0, "{error}");
    }
    let error = diacraft_bpmn::read(V1.as_bytes(), V1.len()).map(drop).unwrap_err();
    assert_eq!((error.kind, shown(&error.words)), (ErrorKind::OutOfMemory, 0));
}

#[test]
fn v7_each_definition_of_an_event_is_a_part_with_its_place_and_its_kind() {
    let definitions = r#"<messageEventDefinition acme:channel="in"/><timerEventDefinition acme:zone="UTC"/>"#;
    let drawing = read(&process(&format!(r#"<intermediateCatchEvent id="E">{definitions}</intermediateCatchEvent>"#)));
    let parts = [
        part(Of::Definition { n: 1, kind: Trigger::Message }, &format!(r#"{BY} acme:channel="in""#), ""),
        part(Of::Definition { n: 2, kind: Trigger::Timer }, &format!(r#"{BY} acme:zone="UTC""#), ""),
    ];
    assert_eq!(node(only(&drawing), "E").settings, settings(parts));
}

#[test]
fn v9_a_text_an_instruction_a_comment_and_a_line_end_come_as_they_are() {
    let setting = |more: &str| format!(r#"<acme:t {more}a="1&#10;2&#9;3">x&#13;y]]&gt;<?go now?><!--c--><![CDATA[<b>]]> </acme:t>"#);
    let task = |content: &str| process(&format!(r#"<task id="T"><extensionElements><!--first-->{content}</extensionElements></task>"#));
    let drawing = read(&task(&setting("")));
    let held = &node(only(&drawing), "T").settings;
    assert_eq!(*held, settings([part(Of::Element, "", &format!("<!--first-->{}", setting(&format!("{BY} "))))]));
    let Node::El(el) = &held.parts[0].content[1] else { panic!("the second is an element") };
    assert_eq!(el.attrs[1], ("a".to_owned(), "1\n2\t3".to_owned()));
    let instruction = Node::Pi { target: "go".to_owned(), data: "now".to_owned() };
    let texts =
        [Node::Text("x\ry]]>".to_owned()), instruction, Node::Comment("c".to_owned()), Node::CData("<b>".to_owned()), Node::Text(" ".to_owned())];
    assert_eq!(el.children, texts);
    // The comment alone is none.
    let drawing = read(&task(""));
    assert_eq!((said(&drawing), &node(only(&drawing), "T").settings), (Vec::new(), &Settings::default()));
}

/// The file, with the second reference to the data object.
fn v15() -> String {
    let model = r#"<resource id="R" name="Clerk" acme:r="1"/>
        <collaboration id="Co" acme:c="1"><participant id="A" name="Shop" processRef="P" acme:p="1"><participantMultiplicity maximum="2" acme:m="1"/></participant></collaboration>
        <process id="P" acme:q="1"><laneSet id="Ls" acme:s="1"><lane id="L" name="Sales" acme:l="1"/></laneSet>
        <dataObject id="O" acme:o="1"/><dataObjectReference id="D" dataObjectRef="O" acme:d="1"/><dataObjectReference id="D2" dataObjectRef="O"/></process>"#;
    file(&format!("{model}{}", diagram("Co", &["A", "L", "D", "D2"].map(shape).concat())))
}

#[test]
fn v15_each_attribute_is_held_by_the_figure_of_its_element() {
    let drawing = read(&v15());
    let page = only(&drawing);
    let one = |of: Of, name: &str| part(of, &format!(r#"{BY} acme:{name}="1""#), "");
    assert_eq!(drawing.resources[0].settings, settings([one(Of::Element, "r")]));
    assert_eq!(page.settings, settings([one(Of::Collaboration, "c")]));
    let pool = [one(Of::Element, "p"), one(Of::Multiplicity, "m"), one(Of::Process, "q"), one(Of::Lanes, "s")];
    assert_eq!(page.pools[0].settings, settings(pool));
    assert_eq!(page.pools[0].lanes[0].settings, settings([one(Of::Element, "l")]));
    assert_eq!(node(page, "D").settings, settings([one(Of::Element, "d"), one(Of::Behind, "o")]));
    assert_eq!(node(page, "D2").settings, settings([one(Of::Behind, "o")]));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME])]);
}

#[test]
fn v21_a_color_that_is_read_is_no_setting_and_any_other_is() {
    let space = r#"xmlns:color="http://www.omg.org/spec/BPMN/non-normative/color/1.0""#;
    let colors = format!(r##"{space} color:background-color="#ffcc00" color:border-color="red" beta:fill="#ffcc00""##);
    let drawing = read(&drawn(r#"<task id="T"/>"#, &shape_with("T", &colors, "")));
    let found = node(only(&drawing), "T");
    assert_eq!(found.look, Look { fill: Some([255, 204, 0]), line: None, text: None });
    let kept = format!(r##"{space} {BY_BETA} color:border-color="red" beta:fill="#ffcc00""##);
    assert_eq!(found.settings, settings([part(Of::Shape, &kept, "")]));
    let color = "http://www.omg.org/spec/BPMN/non-normative/color/1.0";
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 2, vec![color, BETA])]);
}

/// An address and a script in a setting are a value and a text like any other. A file with an entity is refused whole, as it always was.
#[test]
fn v22_nothing_in_a_setting_is_acted_on() {
    let script =
        |more: &str| format!(r#"<acme:script {more}href="http://example.invalid/x.js">fetch("//example.invalid"); "&lt;/x&gt;"</acme:script>"#);
    let task = |content: &str| process(&format!(r#"<task id="T"><extensionElements>{content}</extensionElements></task>"#));
    let drawing = read(&task(&script("")));
    assert_eq!(node(only(&drawing), "T").settings, settings([part(Of::Element, "", &script(&format!("{BY} ")))]));
    let entity = format!(r#"<!DOCTYPE d [<!ENTITY e SYSTEM "file:///etc/passwd">]>{}"#, task("<acme:x>&e;</acme:x>"));
    let error = try_read(&entity).map(drop).unwrap_err();
    assert_eq!((error.kind, error.words.as_str()), (ErrorKind::DocumentType, "it holds a document type or an entity declaration"));
}

/// The drawing is the one without the settings, which the task holds.
#[test]
fn v38_the_settings_of_another_program_change_nothing_that_is_drawn() {
    let model =
        |inside: &str| format!(r#"<startEvent id="s"/><task id="t" name="Check">{inside}</task><sequenceFlow id="f" sourceRef="s" targetRef="t"/>"#);
    let figures = |more: &str| [shape("s"), shape_with("t", more, ""), edge_with("f", "", "")].concat();
    let plain = read(&drawn(&model(""), &figures("")));
    let body = format!(
        r#"<process id="P">{}</process>{}"#,
        model("<extensionElements><x:prop/></extensionElements>"),
        diagram("P", &figures(r##"x:colour="#f00""##))
    );
    let mut drawing = read(&file_with(r#"xmlns:x="urn:vendor""#, &body));
    let vendor = r#"xmlns:x="urn:vendor""#;
    let held = std::mem::take(&mut drawing.pages[0].nodes[1].settings);
    let parts = [part(Of::Element, "", &format!("<x:prop {vendor}/>")), part(Of::Shape, &format!(r##"{vendor} x:colour="#f00""##), "")];
    assert_eq!(held, settings(parts));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec!["urn:vendor"])]);
    assert_eq!(drawing.pages, plain.pages);
    assert!(matches!(drawing.pages[0].links[0].kind, LinkKind::Sequence(_)));
}
