//! The ids and the namespace of a file, and what a data shape, an event and a flow keep of it.

use diacraft_bpmn::model::{Expression, LinkKind, PageIds, Trigger};
use diacraft_bpmn::notes::class;

use super::{diagram, file, file_with, link, node, noted, only, process, read, shape, told};

/// Two collaborations and what they join: the pool of a process with one lane, one of no process, and two processes in no pool.
const SHOP: &str = r#"<collaboration id="Other"><participant id="Z"/></collaboration>
    <collaboration id="Col"><participant id="P" name="Shop" processRef="in"/><participant id="Q" name="Bank"/><messageFlow id="m" sourceRef="a" targetRef="Q"/></collaboration>
    <process id="in"><laneSet><lane id="L"><flowNodeRef>a</flowNodeRef></lane></laneSet><task id="a"/></process>
    <process id="late"><task id="c"/></process><process id="out"><task id="b"/><subProcess id="s"><task id="x"/></subProcess></process>"#;

const POOLS: [Placed; 3] = [("P", (0.0, 0.0, 300.0, 90.0)), ("a", (40.0, 10.0, 50.0, 50.0)), ("Q", (0.0, 200.0, 300.0, 90.0))];

/// What a shape shows, by its id, and its bounds: x, y, width and height.
type Placed = (&'static str, (f64, f64, f64, f64));

fn ids(diagram: &str, collaboration: &str, process: &str) -> PageIds {
    PageIds { diagram: diagram.into(), collaboration: collaboration.into(), process: process.into() }
}

#[test]
fn a_file_says_what_it_is_called_and_where_its_page_begins() {
    let body = format!(
        r#"<process id="Proc"><task id="Tk"/></process><d:BPMNDiagram id="Dia" resolution="72"><d:BPMNPlane bpmnElement="Proc">{}</d:BPMNPlane></d:BPMNDiagram>"#,
        shape("Tk", (300.0, 120.0, 72.0, 54.0))
    );
    let drawing = read(&file_with(r#"id="Defs" targetNamespace="http://example.com/a""#, &body));
    assert_eq!((drawing.definitions_id.as_ref(), drawing.target_namespace.as_ref()), ("Defs", "http://example.com/a"));
    let page = only(&drawing);
    assert_eq!(page.ids, ids("Dia", "", "Proc"));
    assert_eq!((page.size, page.origin, page.resolution), (Some((2.0, 1.75)), Some((264.0, 84.0)), Some(72.0)));
}

#[test]
fn a_resolution_is_kept_only_where_the_number_of_the_file_is_used() {
    let of = |more: &str| {
        let body =
            format!(r#"<d:BPMNDiagram {more}><d:BPMNPlane bpmnElement="p">{}</d:BPMNPlane></d:BPMNDiagram>"#, shape("a", (0.0, 0.0, 96.0, 96.0)));
        only(&read(&file(&format!(r#"<process id="p"><task id="a"/></process>{body}"#)))).resolution
    };
    let found = ["", r#"resolution="96""#, r#"resolution="0""#, r#"resolution="1e9""#, r#"resolution="dense""#, r#"resolution=" 300 ""#].map(of);
    assert_eq!(found, [None, Some(96.0), None, None, None, Some(300.0)]);
}

/// An id that is no name of XML, has a colon or is too long cannot stand in a file that DiaCraft writes, and neither can a namespace with a line end or one that is too long.
#[test]
fn an_id_and_a_namespace_that_no_file_could_have_are_not_kept() {
    let long = "a".repeat(256);
    let of = |id: &str, space: &str| {
        let plane = shape("a", (0.0, 0.0, 9.0, 9.0));
        let body =
            format!(r#"<process id="{id}"><task id="a"/></process><d:BPMNDiagram id="{id}"><d:BPMNPlane>{plane}</d:BPMNPlane></d:BPMNDiagram>"#);
        let drawing = read(&file_with(&format!(r#"id="{id}" targetNamespace="{space}""#), &body));
        (drawing.definitions_id.to_string(), drawing.target_namespace.to_string(), drawing.pages[0].ids.clone())
    };
    for id in ["9 x", "9x", "a b", "a:b", "", "x&quot; y=&quot;", &long] {
        assert_eq!(of(id, "urn:a&#10;b"), (String::new(), String::new(), PageIds::default()), "{id}");
    }
    for reserved in ["http://www.w3.org/XML/1998/namespace", "http://www.w3.org/2000/xmlns/"] {
        assert_eq!(of("Ok", reserved).1, "", "no element may declare it as its default namespace");
    }
    let space = "u".repeat(1_025);
    assert_eq!(of("Ok", &space).1, "");
    assert_eq!(of("Ok", &space[1..]).1, &space[1..]);
    assert_eq!(of(&long[1..], "u").0, &long[1..]);
}

/// A process that two diagrams show is one, and only the page that has its id can give it back.
#[test]
fn an_id_is_kept_once() {
    let plane = |id: &str, of: &str| {
        format!(r#"<d:BPMNDiagram id="{id}"><d:BPMNPlane bpmnElement="{of}">{}</d:BPMNPlane></d:BPMNDiagram>"#, shape("a", (0.0, 0.0, 9.0, 9.0)))
    };
    let body = format!(r#"<process id="p"><task id="a"/></process>{}{}{}"#, plane("one", "p"), plane("two", "p"), plane("one", "p"));
    let drawing = read(&file_with(r#"id="d""#, &body));
    let found: Vec<_> = drawing.pages.iter().map(|page| page.ids.clone()).collect();
    assert_eq!(found, [ids("one", "", "p"), ids("two", "", ""), ids("", "", "")]);
    // The task had the id first, and the root before the process.
    let body = format!(
        r#"<process id="q"><task id="p"/></process><process id="p"><task id="b"/></process>{}"#,
        diagram("p", "", &shape("b", (0.0, 0.0, 9.0, 9.0)))
    );
    assert_eq!(only(&read(&file(&body))).ids.process.as_ref(), "");
    let body = format!(r#"<process id="p"><task id="a"/></process>{}"#, diagram("p", "", ""));
    let drawing = read(&file_with(r#"id="p""#, &body));
    assert_eq!((drawing.definitions_id.as_ref(), only(&drawing).ids.process.as_ref()), ("p", ""));
    // A diagram that takes the id of a task would take it from the task's shape.
    let body = format!(r#"<process id="q"><task id="dia"/></process>{}"#, diagram("q", "", &shape("dia", (0.0, 0.0, 9.0, 9.0))));
    assert_eq!(only(&read(&file(&body))).ids, ids("", "", "q"));
}

fn shapes(all: &[Placed]) -> String {
    all.iter().map(|(of, bounds)| shape(of, *bounds)).collect()
}

#[test]
fn a_page_of_pools_keeps_its_collaboration_the_process_of_each_pool_and_that_of_the_rest() {
    let rest = [("b", (0.0, 400.0, 50.0, 50.0)), ("s", (90.0, 400.0, 50.0, 50.0))];
    let drawing = read(&file(&format!("{SHOP}{}", diagram("Col", "", &format!("{}{}", shapes(&POOLS), shapes(&rest))))));
    let page = only(&drawing);
    assert_eq!(page.ids, ids("dia", "Col", "out"));
    assert_eq!(page.pools.iter().map(|pool| pool.process.as_ref()).collect::<Vec<_>>(), ["in", ""]);
    // A page on which nothing is outside the pools has no process of its own.
    assert_eq!(only(&read(&file(&format!("{SHOP}{}", diagram("Col", "", &shapes(&POOLS)))))).ids, ids("dia", "Col", ""));
}

#[test]
fn a_plane_that_names_no_collaboration_keeps_that_of_what_it_shows() {
    let flow = r#"<d:BPMNEdge bpmnElement="m"><i:waypoint x="65" y="60"/><i:waypoint x="65" y="200"/></d:BPMNEdge>"#;
    let drawing = read(&file(&format!("{SHOP}{}", diagram("s", "", &format!("{}{flow}", shapes(&POOLS))))));
    let page = only(&drawing);
    assert_eq!((page.links.len(), &page.ids), (1, &ids("dia", "Col", "")));
    // What a sub-process holds is no process, and the pool has its process though the plane names it.
    let inside = shape("x", (0.0, 0.0, 50.0, 50.0));
    assert_eq!(only(&read(&file(&format!("{SHOP}{}", diagram("s", "", &inside))))).ids, ids("dia", "", ""));
    let drawing = read(&file(&format!("{SHOP}{}", diagram("in", "", &shapes(&POOLS)))));
    assert_eq!((only(&drawing).ids.process.as_ref(), only(&drawing).pools[0].process.as_ref()), ("", "in"));
}

#[test]
fn a_file_without_a_diagram_keeps_the_ids_too() {
    let drawing = read(&file(SHOP));
    let page = only(&drawing);
    assert_eq!(page.ids, ids("", "Other", "late"));
    assert_eq!(page.pools.iter().map(|pool| pool.process.as_ref()).collect::<Vec<_>>(), ["", "in", ""]);
    assert_eq!((page.size, page.origin, page.resolution), (None, None, None));
}

/// A process with lanes that no participant shows gets a pool, whose process it is.
#[test]
fn a_pool_that_was_added_round_lanes_has_their_process() {
    let body = r#"<process id="p"><laneSet><lane id="L"><flowNodeRef>a</flowNodeRef></lane></laneSet><task id="a"/></process>"#;
    let of_lanes = shapes(&[("L", (0.0, 0.0, 300.0, 90.0)), ("a", (40.0, 10.0, 50.0, 50.0))]);
    for file in [file(body), file(&format!("{body}{}", diagram("p", "", &of_lanes)))] {
        let drawing = read(&file);
        assert_eq!((only(&drawing).pools[0].process.as_ref(), only(&drawing).ids.process.as_ref()), ("p", ""));
        // The file has no participant, so the pool has no id: two things with one would lose it when the drawing is saved.
        assert_eq!(only(&drawing).pools[0].label.id.as_ref(), "");
        assert_eq!(noted(&drawing, class::POOL_ADDED), (1, vec!["p"]));
    }
}

#[test]
fn the_shapes_of_one_data_object_or_store_keep_which_it_is() {
    let drawing = read(&file(
        r#"<dataStore id="st" name="CRM"/><process id="p"><dataObject id="o"/><dataObjectReference id="r1" dataObjectRef="o"/><dataObjectReference id="r2" dataObjectRef="o"/>
        <dataObjectReference id="r3"/><dataObjectReference id="r4" dataObjectRef="none"/><dataObjectReference id="r5" dataObjectRef="st"/>
        <dataStoreReference id="t1" dataStoreRef="st"/><dataStoreReference id="t2" dataStoreRef="o"/><task id="a"/></process>"#,
    ));
    let found = ["r1", "r2", "r3", "r4", "r5", "t1", "t2", "a"].map(|id| node(&drawing, id).object.as_ref());
    assert_eq!(found, ["o", "o", "", "", "", "st", "", ""]);
}

#[test]
fn an_event_with_several_definitions_keeps_which_they_are() {
    let drawing = read(&file(
        r#"<signalEventDefinition id="sig"/><process id="p"><startEvent id="one"><timerEventDefinition/></startEvent>
        <startEvent id="two"><timerEventDefinition/><eventDefinitionRef>sig</eventDefinitionRef><messageEventDefinition/></startEvent>
        <startEvent id="all" parallelMultiple="true"><messageEventDefinition/><messageEventDefinition/></startEvent><endEvent id="none"/></process>"#,
    ));
    let found = ["one", "two", "all", "none"].map(|id| node(&drawing, id).triggers.clone());
    // Those that the event holds itself come first, as the reader has gathered them.
    assert_eq!(found, [vec![], vec![Trigger::Timer, Trigger::Message, Trigger::Signal], vec![Trigger::Message; 2], vec![]]);
}

#[test]
fn a_flow_keeps_its_condition_whatever_it_shows_of_it() {
    let drawing = read(&process(
        r#"<task id="a" default="f2"/><exclusiveGateway id="g"><documentation/></exclusiveGateway><task id="b"/>
        <sequenceFlow id="f1" sourceRef="a" targetRef="g"><conditionExpression language="urn:l"> x &gt; <![CDATA[1 & y]]>
</conditionExpression></sequenceFlow>
        <sequenceFlow id="f2" sourceRef="a" targetRef="b"><conditionExpression>else</conditionExpression></sequenceFlow>
        <sequenceFlow id="f3" sourceRef="g" targetRef="b"><conditionExpression>yes</conditionExpression></sequenceFlow>
        <sequenceFlow id="f4" sourceRef="a" targetRef="b"><conditionExpression> </conditionExpression></sequenceFlow>
        <sequenceFlow id="f5" sourceRef="a" targetRef="b"/>
        <sequenceFlow id="f6" sourceRef="a" targetRef="b"><conditionExpression language="urn:l"/></sequenceFlow>"#,
    ));
    let condition = |text: &str, language: &str| Some(Expression { text: text.into(), language: language.into() });
    let found = ["f1", "f2", "f3", "f4", "f5", "f6"].map(|id| link(&drawing, id).condition.clone());
    let expected = [condition(" x > 1 & y\n", "urn:l"), condition("else", ""), condition("yes", ""), None, None, condition("", "urn:l")];
    assert_eq!(found, expected);
    assert!(drawing.notes.get(class::EXPRESSION_NOT_KEPT).is_none());
    // One that has no row is a detail.
    let drawing = read(&process(r#"<complexGateway id="g"><activationCondition>x</activationCondition></complexGateway>"#));
    assert_eq!((noted(&drawing, class::EXPRESSION_NOT_KEPT).0, noted(&drawing, class::DETAILS_KEPT).0), (0, 1));
}

#[test]
fn a_condition_past_the_limit_of_a_text_is_cut_and_told() {
    let long = "x".repeat(diacraft_bpmn::MAX_TEXT_CHARS + 1);
    let flow = format!(r#"<sequenceFlow id="f" sourceRef="a" targetRef="a"><conditionExpression>{long}</conditionExpression></sequenceFlow>"#);
    let drawing = read(&process(&format!(r#"<task id="a"/>{flow}"#)));
    assert_eq!(link(&drawing, "f").condition.as_ref().unwrap().text.as_ref(), &long[1..]);
    assert_eq!(noted(&drawing, class::TEXT_CUT), (1, vec!["f"]));
}

/// The way in: a sequence flow between two pools and a message flow inside one, which BPMN forbids and a drawing may hold, open with their ids.
#[test]
fn a_flow_that_bpmn_forbids_is_read_with_its_id() {
    let body = r#"<collaboration id="Col"><participant id="P" processRef="p"/><participant id="Q" processRef="q"/><messageFlow id="flow_1_9" sourceRef="t" targetRef="v"/></collaboration>
        <process id="p"><task id="t"/><task id="v"/><sequenceFlow id="flow_1_8" sourceRef="t" targetRef="u"/></process><process id="q"><task id="u"/></process>"#;
    let drawing = read(&file(body));
    assert_eq!((link(&drawing, "flow_1_9").kind, only(&drawing).links.len()), (LinkKind::Message, 2));
    assert!(matches!(link(&drawing, "flow_1_8").kind, LinkKind::Sequence(_)));
    assert_eq!(told(&drawing), [class::LAYOUT_MADE]);
}
