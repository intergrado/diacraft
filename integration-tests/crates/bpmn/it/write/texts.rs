//! The text of a file: what is escaped and left out, the numbers, the namespaces and the last child of the root.

use diacraft_bpmn::write::{Ids, Refusal, write};
use diacraft_container::xml::parse;

use super::make::{activity, common, event, flow, key, node, nodes, one_process, task, text};
use super::model::{Artifact, Called, DataKind, Expression, Key, Position, Row, Scope, Task, Trigger, Work};
use super::{all, by_id, first, root, try_written, written};

/// Markup, the end of a CDATA section, white space of every sort, and two characters that XML does not allow.
const HOSTILE: &str = "a<b>&\"'\n\r\n\tend]]>\u{1}\u{FFFE}";
/// What of it a file holds.
const KEPT: &str = "a<b>&\"'\n\r\n\tend]]>";

#[test]
fn a_hostile_text_comes_back_as_it_was_but_for_what_xml_does_not_allow() {
    let mut step = task(1, HOSTILE);
    step.common.documentation = text(HOSTILE);
    step.common.rows = vec![Row { name: text("R"), value: Some(text(HOSTILE)), ..Row::default() }];
    let mut way = flow(2, 1, 1);
    way.condition = Some(Expression { text: text(HOSTILE), language: text("") });
    let note = Artifact::Annotation { common: common(key(3), ""), text: text(HOSTILE) };
    let file = one_process(Scope { nodes: vec![step], flows: vec![way], artifacts: vec![note], ..Scope::default() });
    let whole = try_written(&file).unwrap();
    assert_eq!(whole.dropped, 10);
    let whole = String::from_utf8(whole.bytes).unwrap();
    assert!(whole.contains("name=\"a&lt;b>&amp;&quot;'&#10;&#13;&#10;&#9;end]]>\""), "{whole}");
    assert!(whole.contains("<bpmn:documentation>a&lt;b&gt;&amp;\"'\n&#13;\n\tend]]&gt;</bpmn:documentation>"), "{whole}");

    let root = parse(whole.as_bytes()).unwrap();
    let step = by_id(&root, "activity_1_1");
    assert_eq!(step.attr("name"), Some(KEPT));
    assert_eq!(step.child("documentation").unwrap().text(), KEPT);
    assert_eq!(all(step, "diacraft:row")[0].attr("value"), Some(KEPT));
    assert_eq!(by_id(&root, "flow_1_2").child("conditionExpression").unwrap().text(), KEPT);
    assert_eq!(by_id(&root, "artifact_1_3").child("text").unwrap().text(), KEPT);
    let drawing = diacraft_bpmn::read(whole.as_bytes(), 1 << 28).unwrap();
    assert_eq!(drawing.pages[0].nodes[0].label.name.as_ref(), KEPT);
    assert_eq!(drawing.pages[0].nodes[0].label.documentation.as_ref(), KEPT);
}

#[test]
fn a_text_of_nothing_that_xml_allows_is_no_text() {
    let mut step = task(1, "\u{1}\u{2}");
    step.common.documentation = text("\u{3}");
    let whole = try_written(&nodes(vec![step])).unwrap();
    assert_eq!(whole.dropped, 3);
    let whole = String::from_utf8(whole.bytes).unwrap();
    assert!(whole.contains("<bpmn:task id=\"activity_1_1\"/>"), "{whole}");
}

#[test]
fn a_character_that_is_left_out_in_two_places_counts_once() {
    let steps = vec![
        node(1, "a\u{1}", activity(Work::Call(Called::GlobalTask(Task::User)))),
        node(2, "b\u{1}", event(Position::IntermediateThrowing, &[Trigger::Link])),
    ];
    let store = super::make::data(3, "c\u{1}", DataKind::Store { shared: None });
    let file = one_process(Scope { nodes: steps, data: vec![store], ..Scope::default() });
    assert_eq!(try_written(&file).unwrap().dropped, 3);
    let root = root(&file);
    let named = |name| all(&root, name)[0].attr("name");
    assert_eq!([named("bpmn:globalUserTask"), named("bpmn:linkEventDefinition"), named("bpmn:dataStore")], [Some("a"), Some("b"), Some("c")]);
}

#[test]
fn a_number_has_at_most_three_places_and_no_sign_on_zero() {
    let mut file = first();
    let shape = &mut file.pages[0].diagram.shapes[0];
    (shape.bounds.x, shape.bounds.y) = (-0.0004, 0.0005);
    (shape.bounds.width, shape.bounds.height) = (999_999.999_6, 12.340_1);
    assert!(written(&file).contains(r#"<dc:Bounds x="0" y="0.001" width="1000000" height="12.34"/>"#), "{}", written(&file));
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300] {
        file.pages[0].diagram.shapes[0].bounds.x = value;
        assert_eq!(try_written(&file).unwrap_err(), Refusal::Fault("x is no number".to_owned()), "{value}");
    }
}

#[test]
fn the_relationship_stands_last_on_a_line_of_its_own_with_the_namespaces_it_declares() {
    let last = r#"<bpmn:relationship type="BPSimData" xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpmn:extensionElements><bpsim:BPSimData/> </bpmn:extensionElements></bpmn:relationship>"#;
    let file = first();
    let whole = write(&file, &Ids::of(&file), Some(&parse(last.as_bytes()).unwrap())).unwrap().bytes;
    let before = written(&file);
    let before = before.strip_suffix("</bpmn:definitions>\n").unwrap();
    assert_eq!(String::from_utf8(whole).unwrap(), format!("{before}  {last}\n</bpmn:definitions>\n"));

    let mut damaged = parse(last.as_bytes()).unwrap();
    damaged.name = "a b".to_owned();
    let error = write(&file, &Ids::of(&file), Some(&damaged)).unwrap_err();
    assert!(matches!(&error, Refusal::Fault(words) if words.contains("cannot be written")), "{error}");
}

#[test]
fn a_file_keeps_its_namespace_when_it_can_be_one() {
    let mut file = first();
    let spaces = |file: &super::model::File| {
        let root = root(file);
        (root.attr("xmlns").unwrap().to_owned(), root.attr("targetNamespace").unwrap().to_owned())
    };
    let both = |space: &str| (space.to_owned(), space.to_owned());
    let most = "n".repeat(1_024);
    for kept in ["http://example.com/a", most.as_str()] {
        file.namespace = Some(text(kept));
        assert_eq!(spaces(&file), both(kept));
    }
    let more = format!("{most}n");
    // No element may declare the last two as its default namespace.
    let reserved = ["http://www.w3.org/XML/1998/namespace", "http://www.w3.org/2000/xmlns/"];
    for kept in ["", "http://example.com/\n", more.as_str(), reserved[0], reserved[1]] {
        file.namespace = Some(text(kept));
        assert_eq!(spaces(&file), both("urn:app.diacraft:bpmn"), "{kept:?}");
    }
}

#[test]
fn the_root_and_the_process_say_what_the_drawing_says() {
    let mut file = first();
    file.name = text("Orders");
    file.kept = vec![(Key::Definitions, text("Defs")), (Key::Diagram(1), text("Dia"))];
    file.pages[0].diagram.documentation = text("Why");
    for (is_public, word) in [(Some(true), Some("Public")), (Some(false), Some("Private")), (None, None)] {
        file.pages[0].processes[0].is_public = is_public;
        assert_eq!(by_id(&root(&file), "process_1").attr("processType"), word);
    }
    let root = root(&file);
    let said: Vec<&str> = root.attrs.iter().filter(|(name, _)| !name.starts_with("xmlns")).map(|(_, value)| value.as_str()).collect();
    assert_eq!(said, ["Defs", "Orders", "urn:app.diacraft:bpmn", "DiaCraft", "0.3.1"]);
    assert_eq!(by_id(&root, "Dia").attr("documentation"), Some("Why"));
    assert_eq!(all(&root, "bpmndi:BPMNPlane")[0].attr("id"), Some("Dia_plane"));
}
