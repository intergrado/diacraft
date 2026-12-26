//! The root elements that a diagram seldom shows: each is read once, and whatever names it leads to it.

use diacraft_bpmn::model::Of;
use diacraft_bpmn::notes::class;

use super::{details, diagram, file, file_with, kept, link, named, names, node, noted, process, read, roots, told};

/// The start event `id` that waits for the message `Msg`.
fn waits(id: usize) -> String {
    format!(r#"<startEvent id="S{id}"><messageEventDefinition messageRef="Msg"/></startEvent>"#)
}

#[test]
fn a_message_that_ten_events_name_is_read_once() {
    let events: String = (0..10).map(waits).collect();
    let drawing = read(&file(&format!(r#"<message id="Msg" name="Paid"/><process id="p">{events}</process>"#)));
    assert_eq!((roots(&drawing), kept(&drawing)), (vec![("Msg", false)], 11));
    for id in 0..10 {
        assert_eq!(named(&node(&drawing, &format!("S{id}")).settings), [("Msg", 0)]);
    }
}

/// What an event names is the event's, and what nothing drawn leads to is the document's, in the order of the file.
#[test]
fn bpmndet_v10_what_nothing_drawn_leads_to_is_the_documents() {
    let body = r#"<message id="M1" name="Paid"/><message id="M2" name="Sent" itemRef="I"/><error id="E" errorCode="7"/><itemDefinition id="I" structureRef="x"/>
        <process id="p"><startEvent id="S"><messageEventDefinition messageRef="M1"/></startEvent></process>"#;
    let drawing = read(&file(body));
    assert_eq!(roots(&drawing), [("M1", false), ("M2", true), ("E", true), ("I", true)]);
    assert_eq!(named(&drawing.settings), [("M2", 1), ("E", 2), ("I", 3)]);
    assert_eq!(named(&drawing.roots[1].settings), [("I", 3)]);
    assert_eq!((kept(&drawing), told(&drawing), drawing.passed_over), (5, vec![class::DETAILS_KEPT], 0));
}

/// Two definitions of links may name each other. Each is a root element that nothing drawn leads to, and the read ends.
#[test]
fn two_root_elements_that_name_each_other_end_the_read() {
    let links = r#"<linkEventDefinition id="A" name="a"><target>B</target></linkEventDefinition>
        <linkEventDefinition id="B" name="b"><source>A</source><target>A</target></linkEventDefinition>"#;
    let drawing = read(&file(&format!(r#"{links}<process id="p"><task id="T"/></process>"#)));
    assert_eq!((roots(&drawing), kept(&drawing)), (vec![("A", true), ("B", true)], 2));
}

/// An operation leads to the interface that holds it, which is read once however many name one.
#[test]
fn bpmndet_v17_a_hundred_tasks_name_the_operations_of_one_interface() {
    let operation = |at: usize| format!(r#"<operation id="O{at}" name="o{at}"><inMessageRef>Msg</inMessageRef></operation>"#);
    let operations: String = (0..100).map(operation).collect();
    let tasks: String = (0..100).map(|at| format!(r#"<serviceTask id="T{at}" operationRef="O{at}"/>"#)).collect();
    let roots_of = format!(r#"<message id="Msg" name="m"/><interface id="If" name="i">{operations}</interface>"#);
    let drawing = read(&file(&format!(r#"{roots_of}<process id="p">{tasks}</process>"#)));
    assert_eq!((roots(&drawing), kept(&drawing)), (vec![("Msg", false), ("If", false)], 102));
    for at in 0..100 {
        assert_eq!(named(&node(&drawing, &format!("T{at}")).settings), [(format!("O{at}").as_str(), 1)]);
    }
    assert_eq!(named(&drawing.roots[1].settings), [("Msg", 0)], "once, though every operation takes it");
}

/// A message that an envelope shows is no detail that nothing shows, and what it says more than its name is with the envelope.
#[test]
fn bpmndet_v6_a_message_that_an_envelope_shows_is_drawn() {
    let model = r#"<itemDefinition id="I" structureRef="x"/><message id="Msg" name="Invoice" itemRef="I"/><collaboration id="c"><participant id="A"/><participant id="B"/>
        <messageFlow id="M" sourceRef="A" targetRef="B" messageRef="Msg"/></collaboration>"#;
    let edge = |visible: &str| {
        let points = r#"<i:waypoint x="0" y="0"/><i:waypoint x="0" y="90"/></d:BPMNEdge></d:BPMNPlane>"#;
        let edge = format!(r#"<d:BPMNEdge id="E" bpmnElement="M" {visible}>{points}"#);
        read(&file(&format!("{model}{}", diagram("", "c", &["A", "B"]).replace("</d:BPMNPlane>", &edge))))
    };
    let drawing = edge(r#"messageVisibleKind="initiating""#);
    let flow = link(&drawing, "M");
    assert!(flow.settings.parts.is_empty(), "the envelope says which message it is");
    let envelope = &flow.envelope.as_ref().unwrap().settings;
    assert_eq!((names(envelope, Of::Element), named(envelope)), (vec!["itemRef".to_owned()], vec![("I", 0)]));
    assert_eq!((roots(&drawing), kept(&drawing)), (vec![("I", false)], 2), "the data type, and that the message names it");
    let drawing = edge("");
    assert_eq!(details(&link(&drawing, "M").settings, Of::Element), r#"<details messageRef="Msg"/>"#);
    assert_eq!((roots(&drawing), kept(&drawing)), (vec![("I", false), ("Msg", false)], 3));
}

/// An element that says nothing but its id is kept when something that is kept names it, a setting of another program among them.
#[test]
fn an_element_with_an_id_alone_is_kept_when_something_names_it() {
    let model = |more: &str| {
        format!(
            r#"<signal id="Sig"/><error id="Err"/><process id="p"><startEvent id="S"><signalEventDefinition id="Def" {more}/></startEvent></process>"#
        )
    };
    let definition = Of::Definition { n: 1, kind: diacraft_bpmn::model::Trigger::Signal };
    let drawing = read(&file(&model("")));
    assert_eq!((roots(&drawing), kept(&drawing)), (Vec::new(), 0));
    let drawing = read(&file(&model(r#"signalRef="Sig""#)));
    assert_eq!((roots(&drawing), kept(&drawing)), (vec![("Sig", false)], 2));
    assert_eq!(names(&node(&drawing, "S").settings, definition), ["signalRef"]);
    let drawing = read(&file(&model(r#"o:of="Def" o:by="Err""#)));
    assert_eq!((roots(&drawing), names(&node(&drawing, "S").settings, definition)), (vec![("Err", true)], vec!["id".to_owned()]));
    assert_eq!(noted(&drawing, class::SETTINGS_NAMES), (0, Vec::new()), "both ids are kept");
}

/// The target of a link event may stand at the root, and then the event leads to it as to a message. Two of the root that name each other lead nowhere, so that no ring of entries forms.
#[test]
fn a_link_event_leads_to_the_link_definition_of_the_root_that_it_names() {
    let link = |id: &str, target: &str| format!(r#"<linkEventDefinition id="{id}" name="Next"><target>{target}</target></linkEventDefinition>"#);
    let event = format!(r#"<process id="p"><intermediateThrowEvent id="S" name="Next">{}</intermediateThrowEvent></process>"#, link("Own", "One"));
    let drawing = read(&file(&format!("{}{}{event}", link("One", "Two"), link("Two", "One"))));
    assert_eq!(named(&node(&drawing, "S").settings), [("One", 0)]);
    assert_eq!(roots(&drawing), [("One", false), ("Two", true)]);
    assert!(drawing.roots.iter().all(|root| root.settings.names.is_empty()));
    assert_eq!(noted(&drawing, class::DETAILS_LEFT_OUT), (0, Vec::new()));
}

/// A root element that is left out takes along what names it, and nothing leads to it.
#[test]
fn what_names_a_root_element_that_is_left_out_is_left_out_too() {
    let drawing = read(&file(
        r#"<interface id="If" name="i"/><process id="p" ><task id="T"/><participant/><supportedInterfaceRef>If</supportedInterfaceRef></process>"#,
    ));
    assert_eq!(drawing.roots.len(), 0, "the schema asks an interface for an operation");
    assert_eq!(noted(&drawing, class::DETAILS_LEFT_OUT), (2, vec!["If: interface", "p: supportedInterfaceRef"]));
}

/// Whichever program wrote the file.
#[test]
fn the_name_of_the_root_is_kept() {
    let step = r#"<process id="p"><task id="T"/></process>"#;
    for exporter in ["DiaCraft", "Another"] {
        let drawing = read(&file_with(&format!(r#"name="Orders" exporter="{exporter}""#), step));
        assert_eq!((details(&drawing.settings, Of::Element), kept(&drawing)), (r#"<details name="Orders"/>"#.to_owned(), 1), "{exporter}");
    }
}

/// A file that has none gives none, and tells of none.
#[test]
fn a_file_without_details_has_no_entry() {
    let drawing = read(&process(r#"<task id="T" name="Pay"/><task id="U"/><sequenceFlow id="F" sourceRef="T" targetRef="U"/>"#));
    assert_eq!((drawing.roots.len(), told(&drawing), drawing.passed_over), (0, Vec::new(), 0));
    let settings = drawing.pages.iter().flat_map(|page| [&page.settings, &page.nodes[0].settings, &page.nodes[1].settings, &page.links[0].settings]);
    assert!(settings.chain([&drawing.settings]).all(|settings| settings.parts.is_empty() && settings.names.is_empty()));
}
