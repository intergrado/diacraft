//! The envelopes of message flows, in the plain values of the reader.

use diacraft_bpmn::model::{Envelope, LinkKind};
use diacraft_bpmn::notes::class;

use super::{diagram, file, link, noted, read, said_of, shape, told};

/// A message with something of everything it can say.
const MESSAGE: &str = r#"<message id="M" name="Invoice"><documentation>For the goods</documentation><extensionElements><y:shapeData><y:row name="Cost" value="3"/></y:shapeData></extensionElements></message>"#;

/// Two pools with a task each, the message flows `flows` between the tasks, what stands at the root, and an edge of each flow with the attributes `more`.
fn exchange(root: &str, flows: &[(&str, &str)], more: &str) -> String {
    let all: String = flows.iter().map(|(id, says)| format!(r#"<messageFlow id="{id}" sourceRef="a" targetRef="b" {says}/>"#)).collect();
    let model = format!(
        r#"{root}<collaboration id="k"><participant id="P" processRef="p"/><participant id="Q" processRef="q"/>{all}</collaboration>
        <process id="p"><task id="a"/></process><process id="q"><task id="b"/></process>"#
    );
    let shapes = [
        shape("P", (0.0, 0.0, 600.0, 200.0)),
        shape("Q", (0.0, 300.0, 600.0, 200.0)),
        shape("a", (100.0, 50.0, 100.0, 80.0)),
        shape("b", (100.0, 350.0, 100.0, 80.0)),
    ];
    let edges = flows.iter().map(|(id, _)| {
        format!(r#"<d:BPMNEdge id="E_{id}" bpmnElement="{id}" {more}><i:waypoint x="150" y="130"/><i:waypoint x="150" y="350"/></d:BPMNEdge>"#)
    });
    file(&format!("{model}{}", diagram("k", "", &shapes.into_iter().chain(edges).collect::<String>())))
}

/// The envelope on the flow called `id`.
fn envelope(file: &str, id: &str) -> Option<Envelope> {
    link(&read(file), id).envelope.clone()
}

#[test]
fn an_envelope_is_the_message_that_its_flow_names() {
    for (kind, is_initiating) in [("initiating", true), ("non_initiating", false)] {
        let drawing = read(&exchange(MESSAGE, &[("m", r#"name="Bill" messageRef="M""#)], &format!(r#"messageVisibleKind="{kind}""#)));
        let flow = link(&drawing, "m");
        assert_eq!((flow.kind, flow.label.text.as_ref()), (LinkKind::Message, "Bill"), "the flow keeps its own name");
        let envelope = flow.envelope.as_ref().unwrap();
        let label = &envelope.label;
        let texts = [&label.id, &label.name, &label.documentation, &label.text].map(|text| &**text);
        assert_eq!(texts, ["M", "Invoice", "For the goods", "Invoice"]);
        assert_eq!((said_of(label), envelope.is_initiating), (vec![("Cost", Some("3"))], is_initiating));
        assert_eq!((told(&drawing), drawing.passed_over), (vec![class::UNITS_USED], 0), "the message is drawn, so nothing is lost");
    }
}

#[test]
fn a_flow_whose_edge_asks_for_no_envelope_has_none() {
    let plain = exchange(MESSAGE, &[("m", r#"messageRef="M""#)], "");
    assert_eq!(envelope(&plain, "m"), None);
    let drawing = read(&plain);
    assert_eq!((told(&drawing), drawing.passed_over), (vec![class::UNITS_USED, class::DETAILS_KEPT], 0));
    assert_eq!(noted(&drawing, class::DETAILS_KEPT).0, 2, "the message, and the name the flow has for it");
}

#[test]
fn an_envelope_without_a_message_says_nothing_but_its_kind() {
    let says = r#"messageVisibleKind="initiating""#;
    let blank = Some(Envelope { label: Default::default(), is_initiating: true, settings: Default::default() });
    assert_eq!(envelope(&exchange("", &[("m", "")], says), "m"), blank);
    let lost = exchange(r#"<signal id="S" name="Go"/>"#, &[("m", r#"messageRef="S""#)], says);
    assert_eq!(envelope(&lost, "m"), blank, "a signal is no message");
    assert_eq!(noted(&read(&lost), class::REFERENCE_UNRESOLVED), (1, vec!["m: messageRef"]));
    // A word that BPMN does not know asks for one too.
    let other = envelope(&exchange(MESSAGE, &[("m", r#"messageRef="M""#)], r#"messageVisibleKind="x""#), "m").unwrap();
    assert_eq!((other.label.id.as_ref(), other.is_initiating), ("M", false));
}

#[test]
fn two_flows_that_bring_one_message_have_an_envelope_each() {
    let says = r#"messageRef="M""#;
    let file = exchange(MESSAGE, &[("m", says), ("n", says)], r#"messageVisibleKind="initiating""#);
    let found = ["m", "n"].map(|id| envelope(&file, id).unwrap());
    assert_eq!(found[0], found[1]);
    assert_eq!(found[0].label.id.as_ref(), "M");
}

/// BPMN gives the envelope to message flows alone.
#[test]
fn a_flow_of_another_kind_has_no_envelope() {
    let edge =
        r#"<d:BPMNEdge id="E" bpmnElement="f" messageVisibleKind="initiating"><i:waypoint x="0" y="0"/><i:waypoint x="90" y="0"/></d:BPMNEdge>"#;
    let shapes = [shape("a", (0.0, 0.0, 9.0, 9.0)), shape("b", (90.0, 0.0, 9.0, 9.0))].concat();
    let model = r#"<process id="p"><task id="a"/><task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/></process>"#;
    let drawing = read(&file(&format!("{model}{}", diagram("p", "", &format!("{shapes}{edge}")))));
    assert_eq!((link(&drawing, "f").envelope.as_ref(), told(&drawing)), (None, vec![class::UNITS_USED]));
}
