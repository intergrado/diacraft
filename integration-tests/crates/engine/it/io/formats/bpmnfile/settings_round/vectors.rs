//! The vectors through a drawing: what the file has, what the drawing keeps of it, and the file that is saved.

use std::collections::BTreeMap;
use std::net::TcpListener;

use diacraft_bpmn::model::{Of, Part, Settings};
use diacraft_container::xml::{Node, parse};
use diacraft_engine::Session;
use serde_json::json;

use super::kept::{assert_same, part};
use super::{SCOPES, TEXTS, drawing_of, everything, exported, kept, whole};
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::settings::opening::FILE;
use crate::io::formats::bpmnfile::settings::{SECRET, rows};
use crate::run;
use crate::support::native_common::Dir;

const ACME: &str = r#"xmlns:acme="urn:example:acme""#;

/// A file of two references to one data object in the lane Sales of the pool Shop, with an attribute of another program on each thing that a drawing keeps one of.
const EACH: &str = r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:acme="urn:example:acme" id="Defs" targetNamespace="http://example.com/pay">
  <bpmn:resource id="R" name="Clerk" acme:r="1"/>
  <bpmn:collaboration id="Co" acme:c="1">
    <bpmn:participant id="A" name="Shop" processRef="P" acme:p="1"><bpmn:participantMultiplicity maximum="2" acme:m="1"/></bpmn:participant>
  </bpmn:collaboration>
  <bpmn:process id="P" acme:q="1">
    <bpmn:laneSet id="Ls" acme:s="1"><bpmn:lane id="L" name="Sales" acme:l="1"/></bpmn:laneSet>
    <bpmn:dataObject id="O" acme:o="1"/>
    <bpmn:dataObjectReference id="D" name="Slip" dataObjectRef="O" acme:d="1"/>
    <bpmn:dataObjectReference id="D2" name="Slip" dataObjectRef="O"/>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="Dia">
    <bpmndi:BPMNPlane id="Pla" bpmnElement="Co">
      <bpmndi:BPMNShape id="A_1" bpmnElement="A"><dc:Bounds x="100" y="100" width="600" height="250"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="L_1" bpmnElement="L"><dc:Bounds x="130" y="100" width="570" height="250"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="D_1" bpmnElement="D"><dc:Bounds x="200" y="150" width="36" height="50"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="D2_1" bpmnElement="D2"><dc:Bounds x="400" y="150" width="36" height="50"/></bpmndi:BPMNShape>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>"#;

/// Which element of `EACH` has each attribute.
const ON: [(&str, &str); 9] = [
    ("acme:r", "resource"),
    ("acme:c", "collaboration"),
    ("acme:p", "participant"),
    ("acme:m", "participantMultiplicity"),
    ("acme:q", "process"),
    ("acme:s", "laneSet"),
    ("acme:l", "lane"),
    ("acme:o", "dataObject"),
    ("acme:d", "dataObjectReference"),
];

fn held<const N: usize>(holders: [(&str, Vec<Part>); N]) -> BTreeMap<String, Settings> {
    holders.into_iter().map(|(holder, parts)| (holder.to_owned(), Settings { parts, ..Settings::default() })).collect()
}

/// The file of `s`, what the drawing of that file keeps, and its file, which is the same.
#[track_caller]
fn there_and_back(s: &mut Session, wanted: &BTreeMap<String, Settings>, what: &str) -> String {
    assert_same(&kept::of(doc(s)), wanted, what);
    let first = whole(s);
    let mut again = drawing_of(&first);
    assert_same(&kept::of(doc(&again)), wanted, &format!("{what}, opened again"));
    assert_eq!(whole(&mut again), first, "{what}");
    first
}

#[test]
fn bpmnkeep_v8_each_name_has_the_namespace_it_had_whatever_its_prefix_means_in_the_new_file() {
    let xsi = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;
    let one = r#"xmlns:a="urn:example:one""#;
    let content = [
        format!(r#"<a:one {one} ref="t:T"/>"#),
        r#"<a:two xmlns:a="urn:example:two"/>"#.to_owned(),
        format!(r#"<kind xmlns="urn:example:three" {xsi} xsi:type="a:Kind"/>"#),
        r#"<plain xmlns=""/>"#.to_owned(),
        format!(r#"<a:typed {one} {xsi} xsi:type="tExpression"/>"#),
    ];
    let attributes = format!(r#"{one} xmlns:dc="http://purl.org/dc/elements/1.1/" a:mode="x" dc:creator="Ann""#);
    let wanted = held([("T", vec![part(Of::Element, &attributes, &content.concat())])]);
    let file = there_and_back(&mut drawing_of(SCOPES), &wanted, "V8");
    let declared = r#" xmlns:ns1="http://purl.org/dc/elements/1.1/" xmlns:a="urn:example:one" xmlns:t="http://example.com/pay" "#;
    assert!(file.contains(declared), "{file}");
    // What a value counts on is there too: the type of `kind` is one of the first program, and that of `typed` one of the model.
    for setting in [
        r#"<a:one ref="t:T"/>"#,
        r#"<a:two xmlns:a="urn:example:two"/>"#,
        r#"<kind xmlns="urn:example:three" xsi:type="a:Kind"/>"#,
        r#"<plain xmlns=""/>"#,
        r#"<a:typed xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xsi:type="tExpression"/>"#,
    ] {
        assert!(file.contains(setting), "{setting}: {file}");
    }
}

#[test]
fn bpmnkeep_v9_a_line_end_a_tab_an_instruction_a_comment_and_a_text_come_back_as_they_were() {
    let setting = format!("<!--first--><acme:t {ACME} a=\"1&#10;2&#9;3\">x&#13;y]]&gt;<?go now?><!--c-->&lt;b&gt; </acme:t>");
    let wanted = held([("T", vec![part(Of::Element, "", &setting)])]);
    let file = there_and_back(&mut drawing_of(TEXTS), &wanted, "V9");
    let root = parse(file.as_bytes()).unwrap();
    let el = everything(&root).into_iter().find(|el| el.name == "acme:t").unwrap();
    assert_eq!((el.attr("a"), el.text().as_str()), (Some("1\n2\t3"), "x\ry]]><b> "));

    // The comment alone is nothing that is kept, and nothing is said of it.
    let (before, rest) = TEXTS.split_once("<acme:t ").unwrap();
    let (_, after) = rest.split_once("</acme:t>").unwrap();
    let mut s = drawing_of(&format!("{before}{after}"));
    assert_eq!((rows(doc(&s)), &doc(&s).diacraft), (Vec::new(), &None));
    let (file, answer) = exported(&mut s);
    assert!(!file.contains("first") && !answer.to_string().contains("bpmn_write_settings_"), "{answer}\n{file}");
}

/// The last sentence of the vector: what stands on a diagram, on its plane and on a label.
#[test]
fn bpmnkeep_v14_the_diagram_the_plane_and_a_label_have_their_settings_back() {
    let file = FILE
        .replace(r#"<bpmndi:BPMNDiagram id="Dia">"#, r#"<bpmndi:BPMNDiagram id="Dia" acme:x="1">"#)
        .replace(r#"id="Pla" bpmnElement="Proc">"#, r#"id="Pla" bpmnElement="Proc" acme:x="2">"#)
        .replace(r#"sourceRef="S" targetRef="T">"#, r#"name="go" sourceRef="S" targetRef="T">"#)
        .replace(r#"<di:waypoint x="200" y="118"/>"#, r#"<di:waypoint x="200" y="118"/><bpmndi:BPMNLabel acme:x="3"/>"#);
    let mut s = drawing_of(&file);
    let kept = kept::of(doc(&s));
    for (holder, of, value) in [("p1", Of::Diagram, 1), ("p1", Of::Plane, 2), ("F", Of::Label, 3)] {
        let wanted = part(of, &format!(r#"{ACME} acme:x="{value}""#), "");
        assert!(kept[holder].parts.contains(&wanted), "{holder}: {:?}", kept[holder]);
    }
    let file = there_and_back(&mut s, &kept, "V14");
    let root = parse(file.as_bytes()).unwrap();
    let on =
        |value: &str| everything(&root).into_iter().filter(|el| el.attr("acme:x") == Some(value)).map(|el| el.local().to_owned()).collect::<Vec<_>>();
    assert_eq!((on("1"), on("2"), on("3")), (vec!["BPMNDiagram".to_owned()], vec!["BPMNPlane".to_owned()], vec!["BPMNLabel".to_owned()]));
}

/// The local name of each element of `file` that has the attribute `name`.
fn on(file: &str, name: &str) -> Vec<String> {
    let root = parse(file.as_bytes()).unwrap();
    everything(&root).into_iter().filter(|el| el.attr(name).is_some()).map(|el| el.local().to_owned()).collect()
}

#[test]
fn bpmnkeep_v15_each_attribute_comes_back_on_its_element_and_that_of_a_deleted_resource_in_no_file() {
    let one = |of: Of, name: &str| part(of, &format!(r#"{ACME} acme:{name}="1""#), "");
    let wanted = held([
        ("r1", vec![one(Of::Element, "r")]),
        ("p1", vec![one(Of::Collaboration, "c")]),
        ("A", vec![one(Of::Element, "p"), one(Of::Multiplicity, "m"), one(Of::Process, "q"), one(Of::Lanes, "s")]),
        ("L", vec![one(Of::Element, "l")]),
        ("D", vec![one(Of::Element, "d"), one(Of::Behind, "o")]),
        ("D2", vec![one(Of::Behind, "o")]),
    ]);
    let mut s = drawing_of(EACH);
    let file = there_and_back(&mut s, &wanted, "V15");
    for (attribute, element) in ON {
        assert_eq!(on(&file, attribute), [element], "{attribute}: {file}");
    }

    run(&mut s, "bpmn.resource_delete", json!({"resource": 1}));
    assert!(rows(doc(&s)).iter().all(|(holder, _)| holder != "r1"));
    let without: BTreeMap<String, Settings> = wanted.into_iter().filter(|(holder, _)| holder != "r1").collect();
    let file = there_and_back(&mut s, &without, "V15 without the resource");
    assert_eq!(on(&file, "acme:r"), [""; 0]);
}

#[test]
fn bpmnkeep_v22_an_address_and_a_script_in_a_setting_are_never_used() {
    // Whoever asks for the address is counted here.
    let asked = TcpListener::bind("127.0.0.1:0").unwrap();
    asked.set_nonblocking(true).unwrap();
    let address = format!("http://{}/x.js", asked.local_addr().unwrap());
    let script = format!(r#"<acme:script href="{address}">run({address})</acme:script>"#);
    let file = FILE.replace(r#"<acme:retry times="3"/>"#, &script);
    let mut s = drawing_of(&file);
    let kept = kept::of(doc(&s));
    let there = there_and_back(&mut s, &kept, "V22");
    assert!(there.contains(&script), "{there}");
    let svg = Dir::new();
    run(&mut s, "file.export", json!({"path": svg.path("page.svg")}));
    assert!(asked.accept().is_err(), "somebody asked for the address");
}

#[test]
fn bpmnkeep_v22_a_setting_that_names_an_entity_is_refused_with_the_file_and_nothing_is_read() {
    let dir = Dir::new();
    let named = dir.write("named.txt", SECRET.as_bytes());
    let entity = format!(r#"<!DOCTYPE d [<!ENTITY e SYSTEM "file://{named}">]><bpmn:definitions "#);
    let file = FILE.replacen("<bpmn:definitions ", &entity, 1).replace(">s3cret<", ">&e;<");
    let path = dir.write("m.bpmn", file.as_bytes());
    let mut s = Session::isolated();
    let words = s.execute("file.open", &json!({"path": path})).unwrap_err().to_string();
    let refusal = "m.bpmn holds a document type or an entity declaration, which DiaCraft never reads, so it was not opened.";
    assert!(words.contains(refusal) && !words.contains(SECRET), "{words}");
    assert!(s.document().is_none());
}

/// A file that no writer of DiaCraft makes: the settings of another program stand before DiaCraft's own element.
#[test]
fn bpmnkeep_v23_shape_data_is_read_behind_a_setting_and_written_before_it() {
    let own = r#"<diacraft:shapeData><diacraft:row name="Cost" label="Cost" value="12"/></diacraft:shapeData>"#;
    let file = FILE
        .replace(r#" xmlns:acme="#, r#" xmlns:diacraft="urn:app.diacraft:extension" xmlns:acme="#)
        .replace(r#"<acme:retry times="3"/>"#, &format!(r#"<acme:retry times="3"/>{own}<acme:last/>"#));
    let mut s = drawing_of(&file);
    let kept = kept::of(doc(&s));
    let task = &kept["T"].parts[0];
    let names: Vec<&str> = task.content.iter().filter_map(|node| if let Node::El(el) = node { Some(el.local()) } else { None }).collect();
    assert_eq!(names, ["inputs", "note", "retry", "last"], "DiaCraft's own is no setting");
    let there = there_and_back(&mut s, &kept, "V23");
    let root = parse(there.as_bytes()).unwrap();
    let task = everything(&root).into_iter().find(|el| el.is("serviceTask")).unwrap();
    let extension = task.elements().find(|el| el.is("extensionElements")).unwrap();
    let names: Vec<&str> = extension.elements().map(|el| el.name.as_str()).collect();
    assert_eq!(names, ["diacraft:shapeData", "acme:inputs", "beta:note", "acme:retry", "acme:last"]);
    let row = extension.elements().next().unwrap().elements().find(|row| row.attr("name") == Some("Cost")).unwrap();
    assert_eq!(row.attr("value"), Some("12"));
}
