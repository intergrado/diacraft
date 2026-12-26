//! The settings of a BPMN file that is opened: which shapes, pages and what else of the drawing get a row, and what the entries hold.

use diacraft_doc::{RawAttrs, local_name};

use super::*;

/// The file.
pub(crate) const FILE: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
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
</bpmn:definitions>
"##;

/// A session that has opened `file` as a BPMN file, and the answer.
pub(super) fn told(dir: &Dir, file: &str) -> (Session, Json) {
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({"path": dir.write("m.bpmn", file.as_bytes())}));
    (s, answer)
}

/// The shapes of page 1 by the id that the file gives their element, in the order `of`.
pub(crate) fn shapes(doc: &Document, of: [&str; 3]) -> [u32; 3] {
    let id = |sheet: &Sheet| {
        let section = sheet.section(&SectionKey::new("Property", None))?;
        Some(section.row(&RowKey::name("BpmnId"))?.cells.get("Value")?.value.as_ref()?.text().to_owned())
    };
    let page = doc.page(1).unwrap();
    of.map(|wanted| page.shapes.iter().find(|shape| id(&shape.sheet).as_deref() == Some(wanted)).unwrap_or_else(|| panic!("no {wanted}")).id)
}

/// `nodes` without the text between the elements that holds blanks alone, in all but the element `inputs`, whose text keeps.
fn set_close(nodes: &[RawNode]) -> Vec<RawNode> {
    let kept = nodes.iter().filter(|node| !matches!(node, RawNode::Text(text) if text.trim().is_empty()));
    let close = kept.map(|node| match node {
        RawNode::Element(el) if local_name(&el.name) != "inputs" => {
            RawNode::Element(RawElement { name: Arc::clone(&el.name), attrs: el.attrs.clone(), children: set_close(&el.children) })
        }
        other => other.clone(),
    });
    close.collect()
}

#[test]
fn bpmnkeep_v2_a_file_with_settings_gives_each_holder_a_row_and_the_drawing_their_entries() {
    let dir = Dir::new();
    let (s, _) = told(&dir, FILE);
    let [start, task, flow] = shapes(doc(&s), ["S", "T", "F"]);
    let named = rows(doc(&s));
    let mut holders: Vec<String> = named.iter().map(|(holder, _)| holder.clone()).collect();
    holders.sort();
    let mut expected = vec!["d".to_owned(), "p1".to_owned(), format!("p1.s{task}"), format!("p1.s{flow}")];
    expected.sort();
    assert_eq!(holders, expected);
    assert_eq!(key(doc(&s), 1, start), None, "the start event has no settings");
    let mut values: Vec<String> = named.into_iter().map(|(_, key)| key).collect();
    for value in &values {
        let is_stamp = value.len() == 16 && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        assert!(is_stamp, "{value}");
    }
    let mut entries = keys(doc(&s));
    values.sort();
    entries.sort();
    assert_eq!(values, entries, "each row names an entry, and each entry has a row");
    values.dedup();
    assert_eq!(values.len(), 4);
    assert!(!s.is_dirty());
    assert_eq!(s.history().unwrap().undo_len(), 0, "the open is no step");
}

#[test]
fn bpmnkeep_v2_the_entry_of_the_task_holds_each_setting_with_its_own_declarations() {
    let dir = Dir::new();
    let (s, _) = told(&dir, FILE);
    let [_, task, _] = shapes(doc(&s), ["S", "T", "F"]);
    let key = key(doc(&s), 1, task).unwrap();
    let expected = format!(
        concat!(
            r#"<entry xmlns="urn:app.diacraft:extension" key="{}"><part of="element"><attributes xmlns:acme="urn:example:acme" acme:topic="pay"/><content>"#,
            "<acme:inputs xmlns:acme=\"urn:example:acme\">\n          <acme:input name=\"token\">s3cret</acme:input>\n          <!-- set by the team -->\n",
            "          <acme:input name=\"rule\">a &lt; b &amp;&amp; c</acme:input>\n        </acme:inputs>",
            r#"<beta:note xmlns:beta="urn:example:beta" xml:space="preserve">  two  </beta:note><acme:retry xmlns:acme="urn:example:acme" times="3"/></content></part>"#,
            r#"<part of="loop"><attributes xmlns:acme="urn:example:acme" acme:collection="orders"/></part>"#,
            r##"<part of="shape"><attributes xmlns:beta="urn:example:beta" beta:tint="#abc"/></part></entry>"##,
        ),
        key
    );
    let expected = raw_element(&parse(expected.as_bytes()).unwrap());
    let entries = element(doc(&s)).unwrap().children.iter();
    let mut entries = entries.filter_map(|node| if let RawNode::Element(entry) = node { Some(entry) } else { None });
    let of_task = entries.find(|entry| entry.attrs.get("key") == Some(key.as_str())).unwrap();
    let in_order = |attrs: &RawAttrs| attrs.iter().map(|(name, value)| (name.to_owned(), value.to_owned())).collect::<Vec<_>>();
    assert_eq!((&*of_task.name, in_order(&of_task.attrs)), (&*expected.name, in_order(&expected.attrs)));
    assert_eq!(set_close(&of_task.children), set_close(&expected.children));
}

/// The drawing of a BPMN file keeps its settings in every file until the task is deleted, with no BPMN file written.
#[test]
fn bpmnkeep_v3_and_v5_the_drawing_of_a_bpmn_file_keeps_its_settings_in_every_file_until_the_task_is_deleted() {
    let dir = Dir::new();
    for name in NAMES {
        let (mut s, _) = told(&dir, FILE);
        let there = (rows(doc(&s)), text(doc(&s)));
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut again = opened(&dir.path(name));
        assert_eq!((rows(doc(&again)), text(doc(&again))), there, "{name}");
        assert!(!holding(&dir, name, SECRET).is_empty(), "{name}: the search finds what is there");
        let [_, task, _] = shapes(doc(&again), ["S", "T", "F"]);
        run(&mut again, "shape.delete", json!({"page": 1, "ids": [task]}));
        run(&mut again, "file.save", json!({}));
        assert_eq!(holding(&dir, name, SECRET), Vec::<String>::new(), "{name}, without the task");
        run(&mut again, "edit.undo", json!({}));
        assert_eq!((rows(doc(&again)), text(doc(&again))), there, "{name}, undone");
    }
}

/// The namespaces are all that is ever said of the settings.
#[test]
fn bpmnkeep_v1_the_open_says_whose_settings_it_keeps_and_nothing_that_they_say() {
    let dir = Dir::new();
    let (_, answer) = told(&dir, FILE);
    let sentence = concat!(
        "The file has settings of 2 other programs. DiaCraft does not use them. It keeps them in the drawing and writes them into a BPMN file: ",
        "urn:example:acme, urn:example:beta."
    );
    let warnings = answer["file"]["warnings"].as_array().unwrap();
    assert!(warnings.contains(&json!(sentence)), "{warnings:?}");
    let said = answer.to_string();
    for word in [SECRET, "topic", "platform", "listener", "Engine 8", "orders", "#abc"] {
        assert!(!said.contains(word), "the answer names {word}");
    }
}

#[test]
fn the_open_hides_a_name_and_password_of_a_namespace_and_a_save_keeps_it_whole() {
    let dir = Dir::new();
    let file = FILE.replace("urn:example:acme", "http://user:password@host/x");
    let (mut s, answer) = told(&dir, &file);
    let said = answer.to_string();
    assert!(!said.contains("password"), "the answer names the password: {said}");
    let sentence = concat!(
        "The file has settings of 2 other programs. DiaCraft does not use them. It keeps them in the drawing and writes them into a BPMN file: ",
        "http://host/x, urn:example:beta."
    );
    let warnings = answer["file"]["warnings"].as_array().unwrap();
    assert!(warnings.contains(&json!(sentence)), "{warnings:?}");
    run(&mut s, "file.save_as", json!({"path": dir.path("out.bpmn")}));
    let saved = String::from_utf8(dir.read("out.bpmn")).unwrap();
    assert!(saved.contains("http://user:password@host/x"), "{saved}");
}

/// Two elements with the same settings have one entry between them.
#[test]
fn elements_with_the_same_settings_name_one_entry() {
    let dir = Dir::new();
    let listener = r#"<bpmn:extensionElements><acme:listener event="take"/></bpmn:extensionElements>"#;
    let file = FILE.replace(r#"<bpmn:startEvent id="S"/>"#, &format!(r#"<bpmn:startEvent id="S">{listener}</bpmn:startEvent>"#));
    let file = file.replace(r#"<di:extension><beta:route kind="hand"/></di:extension>"#, "");
    let (s, _) = told(&dir, &file);
    let [start, _, flow] = shapes(doc(&s), ["S", "T", "F"]);
    assert!(key(doc(&s), 1, start).is_some());
    assert_eq!(key(doc(&s), 1, start), key(doc(&s), 1, flow));
    assert_eq!((rows(doc(&s)).len(), keys(doc(&s)).len()), (5, 4));
}

#[test]
fn a_file_with_nothing_of_another_program_gives_no_row_and_no_data() {
    let dir = Dir::new();
    let file = concat!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="Defs"><process id="Proc"><startEvent id="S"/><task id="T"/>"#,
        r#"<sequenceFlow id="F" sourceRef="S" targetRef="T"/></process></definitions>"#
    );
    let (s, answer) = told(&dir, file);
    assert_eq!((rows(doc(&s)), &doc(&s).diacraft), (Vec::new(), &None));
    assert!(!answer.to_string().contains("other program"), "{answer}");
}
