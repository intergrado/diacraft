//! Data on a sequence flow, in the plain values of the reader: an edge that names no element, between a data element and the edge of a flow.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Direction, End, LinkKind};
use diacraft_bpmn::notes::class;

use super::{diagram, file, link, noted, only, read, shape, told};

/// The two associations that the data on the flow stands for, with the ends that the writer gives them at the tasks.
const HALVES: [&str; 2] = [
    r#"<dataOutputAssociation id="x_output"><sourceRef>x_output_port</sourceRef><targetRef>D</targetRef></dataOutputAssociation>"#,
    r#"<dataInputAssociation id="x_input"><sourceRef>D</sourceRef><targetRef>x_input_port</targetRef></dataInputAssociation>"#,
];

/// An edge from `from` to `to`, both of the diagram, that names no element.
fn edge(id: &str, from: &str, to: &str) -> String {
    let end = |name: &str, of: &str| if of.is_empty() { String::new() } else { format!(r#"{name}="{of}""#) };
    let (from, to) = (end("sourceElement", from), end("targetElement", to));
    format!(r#"<d:BPMNEdge id="{id}" {from} {to}><i:waypoint x="150" y="0"/><i:waypoint x="150" y="100"/></d:BPMNEdge>"#)
}

/// The tasks T and U with a flow between them and the data objects D and D2, `out` in T and `into` in U, and `edges` before the edge of the flow and after it.
fn joined([out, into]: [&str; 2], before: &str, after: &str) -> Drawing {
    let model = format!(
        r#"<process id="p"><task id="T">{out}</task><task id="U">{into}</task><sequenceFlow id="f" sourceRef="T" targetRef="U"/><dataObject id="O"/>
        <dataObjectReference id="D" name="Order" dataObjectRef="O"/><dataStoreReference id="S"/></process>"#
    );
    let shapes = [
        shape("T", (0.0, 60.0, 100.0, 80.0)),
        shape("U", (200.0, 60.0, 100.0, 80.0)),
        shape("D", (130.0, -50.0, 40.0, 50.0)),
        shape("S", (130.0, 200.0, 40.0, 50.0)),
    ];
    let flow = r#"<d:BPMNEdge id="E_f" bpmnElement="f"><i:waypoint x="100" y="100"/><i:waypoint x="200" y="100"/></d:BPMNEdge>"#;
    read(&file(&format!("{model}{}", diagram("p", "", &format!("{}{before}{flow}{after}", shapes.concat())))))
}

/// The way in.
#[test]
fn data_on_a_flow_is_one_association_that_ends_on_the_flow() {
    let line = edge("x_di", "S_D", "E_f");
    let drawing = joined(HALVES, "", &line);
    let page = only(&drawing);
    let found = link(&drawing, "x");
    assert_eq!((page.links.len(), found.kind), (2, LinkKind::Association(Direction::One)));
    assert_eq!((found.from, found.to, found.path.len()), (End::Node(2), End::Flow(0), 2));
    assert_eq!(told(&drawing), [class::UNITS_USED], "the two associations it stands for are not missing");
    assert_eq!(drawing.passed_over, 0);
    // The plane may have it before the edge of its flow, and it stands behind the flow then.
    let drawing = joined(HALVES, &line, "");
    assert_eq!(only(&drawing).links.iter().map(|link| link.label.id.as_ref()).collect::<Vec<_>>(), ["x", "f"]);
    assert_eq!((link(&drawing, "x").to, told(&drawing)), (End::Flow(1), vec![class::UNITS_USED]));
}

#[test]
fn an_edge_that_starts_at_the_flow_is_drawn_from_it() {
    let drawing = joined(HALVES, "", &edge("x_di", "E_f", "S_D"));
    let found = link(&drawing, "x");
    assert_eq!((found.from, found.to, found.kind), (End::Flow(0), End::Node(2), LinkKind::Association(Direction::One)));
    assert_eq!(told(&drawing), [class::UNITS_USED]);
}

/// A store holds data as an object does, and an id without the end that DiaCraft gives it is the association's as it is.
#[test]
fn a_data_store_on_a_flow_is_drawn_too() {
    let drawing = joined(["", ""], "", &edge("Line_7", "S_S", "E_f"));
    let found = link(&drawing, "Line_7");
    assert_eq!((found.from, found.to), (End::Node(3), End::Flow(0)));
    let nameless = joined(["", ""], "", &edge("", "S_S", "E_f"));
    assert_eq!(only(&nameless).links[1].label.id.as_ref(), "");
}

/// Nothing is told of a line that stands for associations the file does not have, and one association that is there is found alone.
#[test]
fn a_line_without_its_two_associations_is_drawn_all_the_same() {
    for halves in [["", ""], [HALVES[0], ""], ["", HALVES[1]]] {
        let drawing = joined(halves, "", &edge("x_di", "S_D", "E_f"));
        assert_eq!((link(&drawing, "x").to, told(&drawing)), (End::Flow(0), vec![class::UNITS_USED]), "{halves:?}");
    }
}

/// Each line takes one association each way: one more that no line shows is a detail of its task, with the output that it comes from, and so is one that goes the other way.
#[test]
fn an_association_that_no_line_stands_for_is_missing() {
    let port = r#"<ioSpecification><dataOutput id="y_output_port"/><inputSet/><outputSet><dataOutputRefs>y_output_port</dataOutputRefs></outputSet></ioSpecification>"#;
    let twice = format!("{port}{}{}", HALVES[0], HALVES[0].replace("x_output", "y_output"));
    let line = edge("x_di", "S_D", "E_f");
    let drawing = joined([&twice, HALVES[1]], "", &line);
    assert_eq!((told(&drawing), noted(&drawing, class::DETAILS_KEPT).0), (vec![class::UNITS_USED, class::DETAILS_KEPT], 2));
    let drawing = joined([&twice, HALVES[1]], "", &format!("{line}{}", edge("y_di", "S_D", "E_f")));
    assert_eq!((told(&drawing), only(&drawing).links.len()), (vec![class::UNITS_USED], 3));
    let drawing = joined([HALVES[1], HALVES[0]], "", &line);
    assert_eq!(noted(&drawing, class::NOT_DEPICTED).0, 0);
    let nothing = vec!["x_input: targetRef", "x_output: sourceRef"];
    assert_eq!(
        noted(&drawing, class::DETAILS_LEFT_OUT),
        (2, nothing),
        "out of the target and into the source, where neither names a thing of the file"
    );
}

/// Any other edge without an element is counted as it was.
#[test]
fn an_edge_without_an_element_of_another_form_is_counted() {
    let on_a_flow = (1, vec!["data association to a sequence flow"]);
    for (from, to) in [("S_T", "E_f"), ("E_f", "E_f"), ("E_f", ""), ("", "E_f"), ("S_none", "E_f"), ("E_f", "S_none")] {
        let drawing = joined(["", ""], "", &edge("x_di", from, to));
        assert_eq!((noted(&drawing, class::NOT_CARRIED), only(&drawing).links.len()), (on_a_flow.clone(), 1), "from {from} to {to}");
        assert_eq!(noted(&drawing, class::DI_UNRESOLVED).0, 0);
    }
    for (from, to) in [("S_D", "S_T"), ("", ""), ("S_D", "")] {
        let drawing = joined(["", ""], "", &edge("x_di", from, to));
        assert_eq!(noted(&drawing, class::DI_UNRESOLVED), (1, vec!["x_di"]), "from {from} to {to}");
        assert_eq!((noted(&drawing, class::NOT_CARRIED).0, only(&drawing).links.len()), (0, 1));
    }
}

/// The flow has to be on the page, and so has the data: one that another diagram shows is no place for a line of this one.
#[test]
fn a_line_to_what_the_page_does_not_show_is_counted() {
    let model =
        r#"<process id="p"><task id="T"/><task id="U"/><sequenceFlow id="f" sourceRef="T" targetRef="U"/><dataObjectReference id="D"/></process>"#;
    let tasks = [shape("T", (0.0, 0.0, 9.0, 9.0)), shape("U", (90.0, 0.0, 9.0, 9.0))].concat();
    let data = shape("D", (0.0, 90.0, 9.0, 9.0));
    let flow = r#"<d:BPMNEdge id="E_f" bpmnElement="f"><i:waypoint x="9" y="5"/><i:waypoint x="90" y="5"/></d:BPMNEdge>"#;
    let line = edge("x_di", "S_D", "E_f");
    for (first, second) in [(format!("{tasks}{flow}{line}"), data.clone()), (format!("{tasks}{flow}"), format!("{data}{line}"))] {
        let drawing = read(&file(&format!("{model}{}{}", diagram("p", "", &first), diagram("p", "", &second))));
        assert_eq!(noted(&drawing, class::NOT_CARRIED), (1, vec!["data association to a sequence flow"]));
        assert_eq!(drawing.pages.iter().map(|page| page.links.len()).sum::<usize>(), 1);
    }
}

/// The tasks T and G with the flow `f` between them, a data object D and a note N, `more` in the process and `edges` after the shapes. The edge of `f` is among the `edges` where they hold `F`.
fn with_associations(more: &str, edges: &str) -> Drawing {
    let model = format!(
        r#"<process id="p"><task id="T"/><exclusiveGateway id="G"/><sequenceFlow id="f" sourceRef="T" targetRef="G"/><dataObjectReference id="D"/><textAnnotation id="N"/>{more}</process>"#
    );
    let places = [("T", 0.0, 0.0), ("G", 90.0, 0.0), ("D", 40.0, -50.0), ("N", 40.0, 50.0)];
    let shapes: String = places.iter().map(|(of, x, y)| shape(of, (*x, *y, 9.0, 9.0))).collect();
    let flow = r#"<d:BPMNEdge id="E_f" bpmnElement="f"><i:waypoint x="9" y="5"/><i:waypoint x="90" y="5"/></d:BPMNEdge>"#;
    read(&file(&format!("{model}{}", diagram("p", "", &format!("{shapes}{}", edges.replace('F', flow))))))
}

/// The association `id` as an element of the file, from `from` to `to`.
fn association(id: &str, from: &str, to: &str) -> String {
    format!(r#"<association id="{id}" sourceRef="{from}" targetRef="{to}"/>"#)
}

/// The edge of the association `id`, with the attributes `more`.
fn shown(id: &str, more: &str) -> String {
    format!(r#"<d:BPMNEdge id="{id}_di" bpmnElement="{id}" {more}><i:waypoint x="45" y="50"/><i:waypoint x="45" y="5"/></d:BPMNEdge>"#)
}

/// An association that is an element of the file and ends on a flow is at the own point of the flow, whether the model names the flow or the edge does, and wherever the plane has
/// the edge of the flow.
#[test]
fn an_association_with_an_element_ends_on_the_point_of_its_flow() {
    let (to, from) = (association("x", "D", "f"), association("x", "f", "N"));
    let named = shown("x", r#"sourceElement="S_D" targetElement="E_f""#);
    let cases = [
        (&to, format!("F{}", shown("x", "")), (End::Node(2), End::Flow(0))),
        (&to, format!("{}F", shown("x", "")), (End::Node(2), End::Flow(1))),
        (&to, format!("{named}F"), (End::Node(2), End::Flow(1))),
        (&from, format!("F{}", shown("x", "")), (End::Flow(0), End::Node(3))),
        // The edge wins over the model.
        (&association("x", "N", "T"), format!("F{named}"), (End::Node(2), End::Flow(0))),
    ];
    for (model, edges, ends) in cases {
        let drawing = with_associations(model, &edges);
        let found = link(&drawing, "x");
        assert_eq!(((found.from, found.to), found.path.len()), (ends, 2), "{edges}");
        assert_eq!(noted(&drawing, class::END_UNGLUED).0, 0, "{edges}");
    }
}

/// A flow that the page does not show has no point there, and neither has another association: the end stays where the path has it, and is counted.
#[test]
fn an_association_on_what_has_no_point_ends_where_its_path_does() {
    let drawing = with_associations(&association("x", "D", "f"), &shown("x", ""));
    assert_eq!((link(&drawing, "x").from, link(&drawing, "x").to), (End::Node(2), End::Free));
    assert_eq!(noted(&drawing, class::END_UNGLUED), (1, vec!["x"]));
    let two = format!("{}{}", association("x", "D", "f"), association("y", "N", "x"));
    let drawing = with_associations(&two, &format!("{}{}F", shown("y", ""), shown("x", "")));
    assert_eq!((link(&drawing, "x").to, link(&drawing, "y").to), (End::Flow(2), End::Free));
    assert_eq!(noted(&drawing, class::END_UNGLUED), (1, vec!["y"]));
}

/// A page that DiaCraft lays out says the same of its ends, and no path.
#[test]
fn an_association_on_a_flow_of_a_file_without_a_diagram_names_the_flow() {
    let lines = [association("x", "N", "f"), association("y", "N", "x"), association("z", "N", "T")].concat();
    let model = format!(
        r#"<process id="p"><task id="T"/><task id="U"/><textAnnotation id="N"/>{lines}<sequenceFlow id="f" sourceRef="T" targetRef="U"/></process>"#
    );
    let drawing = read(&file(&model));
    let page = only(&drawing);
    assert_eq!(page.links.iter().map(|link| link.label.id.as_ref()).collect::<Vec<_>>(), ["z", "f", "x"], "what is on a flow comes after it");
    assert_eq!((page.links[2].from, page.links[2].to), (End::Node(2), End::Flow(1)));
    assert_eq!(noted(&drawing, class::END_UNGLUED).0, 0);
}

/// An association may meet a message flow, which has a point as a sequence flow has. One that meets an association is counted.
#[test]
fn an_association_ends_on_a_message_flow_with_a_diagram_and_without_one() {
    let model = r#"<collaboration id="c"><participant id="P" processRef="p"/><participant id="Q" processRef="q"/><messageFlow id="m" sourceRef="T" targetRef="U"/>
        <textAnnotation id="N"/><association id="z" sourceRef="N" targetRef="T"/><association id="x" sourceRef="N" targetRef="m"/><association id="y" sourceRef="N" targetRef="z"/></collaboration>
        <process id="p"><task id="T"/></process><process id="q"><task id="U"/></process>"#;
    let shapes: String = [("T", 0.0), ("U", 200.0), ("N", 400.0)].iter().map(|(of, y)| shape(of, (0.0, *y, 90.0, 60.0))).collect();
    let edges: String = ["y", "x", "z", "m"].iter().map(|of| shown(of, "")).collect();
    for text in [model.to_owned(), format!("{model}{}", diagram("c", "", &format!("{shapes}{edges}")))] {
        let drawing = read(&file(&text));
        let at = |id: &str| only(&drawing).links.iter().position(|link| link.label.id.as_ref() == id).unwrap();
        assert_eq!(link(&drawing, "x").to, End::Flow(at("m")));
        assert!(matches!(link(&drawing, "y").to, End::Free | End::Link(_)), "{:?}", link(&drawing, "y").to);
        assert_eq!(noted(&drawing, class::END_UNGLUED), (1, vec!["y"]));
    }
}
