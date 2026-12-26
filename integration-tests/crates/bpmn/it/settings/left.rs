//! What of other programs nothing in a drawing holds, and what is said of it.

use diacraft_bpmn::model::{Of, Settings};
use diacraft_bpmn::notes::class;

use super::{
    ACME, BETA, attribute, both, diagram, drawn, edge_with, file, file_with, link, marked, node, only, process, read, said, settings, shape,
    shape_with,
};

/// The file has one task that a diagram shows, and what `at` puts elsewhere.
fn beside(at: &str) -> String {
    drawn(&format!(r#"<task id="T"/>{at}"#), &shape("T"))
}

/// Nothing is kept of `file`, and `cases` are said to be left out.
fn assert_left(file: &str, cases: &[&str]) {
    let drawing = read(file);
    let count = u64::try_from(cases.len()).unwrap();
    assert_eq!(said(&drawing), [(class::EXTENSION_IGNORED, count, cases.to_vec())], "{file}");
    assert_eq!(drawing.settings, Settings::default());
    for page in &drawing.pages {
        let mut held = page.nodes.iter().map(|node| &node.settings).chain(page.links.iter().map(|link| &link.settings)).chain([&page.settings]);
        assert!(held.all(|held| held.parts.is_empty()), "{file}");
    }
}

/// Each in a file of its own.
#[test]
fn v14_what_has_no_holder_is_left_out_and_said() {
    let task = r#"<process id="P"><task id="T"/></process>"#;
    let inner = "<extensionElements><acme:x/></extensionElements>";
    assert_left(&file(&format!("{inner}{task}")), &[ACME]);
    let flow = r#"<task id="U"/><sequenceFlow id="F" sourceRef="T" targetRef="U"/>"#;
    let edge = edge_with("F", "", "").replacen("<i:waypoint", r#"<i:waypoint acme:x="1""#, 1);
    assert_left(&drawn(&format!(r#"<task id="T"/>{flow}"#), &[shape("T"), shape("U"), edge].concat()), &[ACME]);
    assert_left(&drawn(r#"<task id="T"/>"#, &shape("T").replace("<c:Bounds", r#"<c:Bounds acme:x="1""#)), &[ACME]);
    assert_left(&beside(r#"<task id="U" acme:x="1"/>"#), &[ACME]);
    assert_left(&process(r#"<task id="T"/><acme:x/>"#), &[ACME]);
    assert_left(&process(r#"<task id="T"><extensionElements>note</extensionElements></task>"#), &["text"]);
}

/// What stands in a technical detail is kept with it: on a root message that only an event names, on a role and in the inputs of an activity. What stands in one
/// that nothing drawn has is not.
#[test]
fn v14_what_stands_in_a_technical_detail_is_kept_with_it() {
    let task = |id: &str, inside: &str| format!(r#"<task id="{id}">{inside}</task>"#);
    let event = r#"<process id="P"><startEvent id="E"><messageEventDefinition messageRef="M"/></startEvent></process>"#;
    let sets = r#"<inputSet><dataInputRefs>In</dataInputRefs></inputSet><outputSet/>"#;
    let ports = format!("<ioSpecification>{}{sets}</ioSpecification>", marked("dataInput", r#"id="In""#, "x", ""));
    let role = marked("potentialOwner", "", "x", "");
    let files = [
        file(&format!(r#"<message id="M" acme:x="1"/>{event}{}"#, diagram("P", &shape("E")))),
        process(&task("T", &role)),
        process(&task("T", &ports)),
    ];
    for file in files {
        assert_eq!(said(&read(&file)), [(class::SETTINGS_KEPT, 1, vec![ACME])], "{file}");
    }
    for inside in [&role, &ports] {
        assert_left(&beside(&task("U", inside)), &[ACME]);
    }
}

/// The same places with a setting that has a holder there: the attributes of a diagram, its plane and a label.
#[test]
fn v14_the_attributes_of_a_diagram_its_plane_and_a_label_are_kept() {
    let at = |word: &str| format!(r#"acme:at="{word}""#);
    let label = format!("<d:BPMNLabel {}/>", at("label"));
    let file = drawn(r#"<task id="T"/>"#, &shape_with("T", "", &label));
    let file = file.replace("<d:BPMNDiagram ", &format!("<d:BPMNDiagram {} ", at("diagram")));
    let drawing = read(&file.replace("<d:BPMNPlane ", &format!("<d:BPMNPlane {} ", at("plane"))));
    let page = only(&drawing);
    assert_eq!(page.settings, settings([attribute(Of::Diagram, "diagram"), attribute(Of::Plane, "plane")]));
    assert_eq!(node(page, "T").settings, settings([attribute(Of::Label, "label")]));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME])]);
}

/// What the table of holders does not name: inputs of an activity that lack what the schema asks for, categories, a global task that nothing calls, lane sets past the first, lanes of
/// lanes, an extension element where the schema has none for a setting.
#[test]
fn an_element_that_the_table_does_not_name_gives_nothing() {
    let task = |inside: &str| process(&format!(r#"<task id="T">{inside}</task>"#));
    let lanes = r#"<laneSet><lane id="L"><flowNodeRef>T</flowNodeRef></lane></laneSet>"#;
    let outer = marked("lane", r#"id="Out""#, "x", r#"<childLaneSet><lane id="In"/></childLaneSet>"#);
    let extension = "<i:extension><acme:x/></i:extension>";
    let files = [
        task(&format!("<ioSpecification>{}</ioSpecification>", marked("dataInput", "", "x", ""))),
        task(r#"<extensionElements acme:x="1"/>"#),
        task(r#"<extensionElements><y:shapeData xmlns:y="urn:app.diacraft:extension"><acme:x/></y:shapeData></extensionElements>"#),
        file(&format!(r#"{}<process id="P"><task id="T"/></process>"#, marked("category", r#"id="C""#, "x", ""))),
        file(&format!(r#"{}<process id="P"><task id="T"/></process>"#, marked("globalTask", r#"id="G""#, "x", ""))),
        process(&format!(r#"{lanes}{}<task id="T"/>"#, marked("laneSet", "", "x", ""))),
        process(&format!(r#"<laneSet>{outer}</laneSet><task id="T"/>"#)),
        drawn(r#"<task id="T"/>"#, &shape("T")).replace("<d:BPMNPlane ", &format!("{extension}<d:BPMNPlane ")),
        drawn(r#"<task id="T"/>"#, &shape_with("T", "", "<extensionElements><acme:x/></extensionElements>")),
        process(&format!(r#"<task id="T">{extension}</task>"#)),
    ];
    for file in files {
        let drawing = read(&file);
        assert_eq!(said(&drawing), [(class::EXTENSION_IGNORED, 1, vec![ACME])], "{file}");
    }
}

/// An element inside a sub-process that no diagram shows is not drawn, so its settings are left out.
#[test]
fn what_no_diagram_shows_loses_its_settings() {
    let inside = [
        marked("task", r#"id="In""#, "x", ""),
        r#"<task id="In2"/>"#.to_owned(),
        r#"<sequenceFlow id="F" sourceRef="In" targetRef="In2" beta:y="1"/>"#.to_owned(),
    ];
    let sub = format!(r#"<subProcess id="S">{}</subProcess>"#, inside.concat());
    assert_left(&drawn(&sub, &shape("S")), &[ACME, BETA]);
    assert_left(&process(&sub), &[ACME, BETA]);
}

/// The first shape of an element in a diagram is drawn, and so is its first edge. What stands on another is left out.
#[test]
fn a_second_depiction_loses_its_settings_and_the_first_keeps_them() {
    let flow = r#"<task id="T"/><task id="U"/><sequenceFlow id="F" sourceRef="T" targetRef="U"/>"#;
    let figures = [
        shape_with("T", r#"acme:at="one""#, ""),
        shape("U"),
        edge_with("F", r#"acme:at="path""#, ""),
        shape_with("T", r#"beta:at="two""#, "").replace("T_1", "T_2"),
        edge_with("F", r#"beta:at="two""#, "").replace("F_1", "F_2"),
    ];
    let drawing = read(&drawn(flow, &figures.concat()));
    let page = only(&drawing);
    assert_eq!(node(page, "T").settings, settings([attribute(Of::Shape, "one")]));
    assert_eq!(link(page, "F").settings, settings([attribute(Of::Shape, "path")]));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME]), (class::EXTENSION_IGNORED, 1, vec![BETA])]);
}

#[test]
fn a_shape_without_an_element_loses_its_settings() {
    let nameless = shape_with("T", r#"acme:x="1""#, "").replace(r#"bpmnElement="T""#, "").replace("T_1", "None");
    assert_left(&drawn(r#"<task id="T"/>"#, &[shape("T"), nameless].concat()), &[ACME]);
}

/// Of two loops the reader takes the later one, and with it its settings.
#[test]
fn the_part_that_is_read_is_the_one_whose_settings_are_kept() {
    let loops = r#"<standardLoopCharacteristics beta:at="1"/><multiInstanceLoopCharacteristics acme:at="late"/>"#;
    let drawing = read(&process(&format!(r#"<task id="T">{loops}</task>"#)));
    assert_eq!(node(only(&drawing), "T").settings, settings([attribute(Of::Loop, "late")]));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME]), (class::EXTENSION_IGNORED, 1, vec![BETA])]);
}

/// A program may have settings that are kept and others that are not. What is left out is told with every program in it.
#[test]
fn one_program_may_stand_in_several_classes() {
    let left = r#"<task id="U"><extensionElements><acme:x beta:y="1"><plain xmlns=""/></acme:x></extensionElements></task>"#;
    let drawing = read(&drawn(&format!("{}{left}", marked("task", r#"id="T""#, "kept", "")), &shape("T")));
    assert_eq!(node(only(&drawing), "T").settings, settings([both(Of::Element, "kept")]));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME]), (class::EXTENSION_IGNORED, 3, vec![ACME, BETA, "no namespace"])]);
}

/// Markup in a text of the standard is no setting. The text is a technical detail, which is kept whole. Where nothing drawn has it, the namespace is counted as it always was.
#[test]
fn markup_in_a_text_of_the_standard_is_no_setting() {
    let text = r#"<documentation>See <b xmlns="http://www.w3.org/1999/xhtml">this</b></documentation>"#;
    let drawing = read(&process(&format!(r#"<task id="T">{text}</task>"#)));
    let parts = &node(only(&drawing), "T").settings.parts;
    assert_eq!((said(&drawing), parts.len()), (Vec::new(), 1));
    assert!(parts[0].details.is_some() && parts[0].attributes.is_empty() && parts[0].content.is_empty(), "{parts:?}");
    assert_left(&beside(&format!(r#"<task id="U">{text}</task>"#)), &["http://www.w3.org/1999/xhtml"]);
}

/// How the text of the file is laid out and read says nothing: comments, blanks, instructions, the names of schemas and what the prefix `xml` stands for.
#[test]
fn what_is_no_setting_goes_without_a_word() {
    let more = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="urn:a a.xsd""#;
    let task = r#"<task id="T"><documentation xml:lang="en">So</documentation><extensionElements>
        <!--acme:x--> <?acme x?>
    </extensionElements><!-- more --></task>"#;
    let drawing = read(&file_with(more, &format!(r#"<process id="P">{task}</process>"#)));
    assert_eq!((said(&drawing), &node(only(&drawing), "T").settings), (Vec::new(), &Settings::default()));
}

/// An attribute with the prefix `xml` is kept where another program's is, and counts as no program.
#[test]
fn an_attribute_of_xml_itself_is_kept_and_names_no_program() {
    let drawing = read(&process(r#"<task id="T" xml:lang="en"/>"#));
    let held = &node(only(&drawing), "T").settings;
    assert_eq!(*held, settings([super::part(Of::Element, r#"xml:lang="en""#, "")]));
    assert!(said(&drawing).is_empty());
}

/// A note shows a namespace in 120 characters.
#[test]
fn a_long_namespace_is_cut_at_120_characters() {
    let long = format!("urn:{}", "n".repeat(300));
    let drawing = read(&process(&format!(r#"<task id="T" xmlns:n="{long}" n:x="1"/><n:y xmlns:n="{long}"/>"#)));
    let shown = &long[..120];
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![shown]), (class::EXTENSION_IGNORED, 1, vec![shown])]);
}

/// A drawing of a file without foreign content is the one it was: nothing is held and nothing is said.
#[test]
fn a_file_of_the_standard_alone_has_no_settings() {
    let drawing = read(&drawn(r#"<task id="T"/>"#, &shape("T")));
    assert_eq!((said(&drawing), &node(only(&drawing), "T").settings), (Vec::new(), &Settings::default()));
    let told: Vec<&str> = drawing.notes.iter().map(|(class, _)| class).collect();
    assert_eq!(told, [class::UNITS_USED]);
}
