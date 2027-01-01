//! The settings of other programs that a drawing holds: they are told by their namespaces alone, no export but those of R23
//! holds one, and one command takes them all out. So are the technical details of a BPMN file.

use std::io::Read;

use diacraft_container::Work;
use diacraft_container::zip::Archive;
use diacraft_doc::{Document, RowKey, SectionKey, Sheet};
use diacraft_engine::{Session, said_name};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::details::V1;
use crate::solutions::process_doc::process_document::readback;
use crate::support::native_common::Dir;
use crate::{Snapshot, run, snapshot};

/// What a setting of the tests says that nobody may read.
const SECRET: &str = "s3cret";

const REMOVE: &str = "document.remove_bpmn_settings";
const REMOVE_DETAILS: &str = "document.remove_bpmn_details";

/// The file: settings of two programs on the definitions, the process, a task and a flow.
const FILE: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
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

/// What V1 says that is a technical detail and nothing else: the date, the message and the expression of the condition.
const HIDDEN: [&str; 3] = ["2027-03-01", "Order paid", "total &gt; 100"];

/// A session that has opened `file` as a BPMN file, and the answer.
fn told(dir: &Dir, file: &str) -> (Session, Value) {
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({"path": dir.write("m.bpmn", file.as_bytes())}));
    (s, answer)
}

/// A BPMN file whose one task has a setting of each namespace of `namespaces`.
fn a_task_with(namespaces: &[String]) -> String {
    let quoted = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\n', "&#10;");
    let settings: String =
        namespaces.iter().enumerate().map(|(at, uri)| format!(r#"<x{at}:a xmlns:x{at}="{}">{SECRET}</x{at}:a>"#, quoted(uri))).collect();
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?><bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" id="D" targetNamespace="http://example.com/n">"#,
            r#"<bpmn:process id="P"><bpmn:task id="T" name="Pay"><bpmn:extensionElements>{}</bpmn:extensionElements></bpmn:task></bpmn:process></bpmn:definitions>"#
        ),
        settings
    )
}

/// `bpmn_settings` of `document.inspect`, `Value::Null` when it is not there.
fn inspected(s: &mut Session) -> Value {
    run(s, "document.inspect", json!({}))["bpmn_settings"].clone()
}

/// The strings of the list `value`, sorted.
fn sorted(value: &Value) -> Vec<String> {
    let mut all: Vec<String> = value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_owned()).collect();
    all.sort();
    all
}

/// How many elements of `doc` have a row that names a setting.
fn rows(doc: &Document) -> usize {
    let has = |sheet: &Sheet| sheet.section(&SectionKey::new("User", None)).and_then(|section| section.row(&RowKey::name("bpmn_settings"))).is_some();
    let of_pages = doc.pages.iter().map(|page| usize::from(has(&page.sheet)) + page.shapes.walk().filter(|(shape, _)| has(&shape.sheet)).count());
    usize::from(has(&doc.sheet)) + of_pages.sum::<usize>()
}

/// Every run of bytes of `bytes` that a reader may come to: the file itself, each entry of it when it is an archive, and each zlib stream in it (a PDF, a PNG).
fn unpacked(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut all = vec![bytes.to_vec()];
    if let Ok(mut archive) = Archive::read(bytes, &diacraft_container::Limits::default()) {
        for at in 0..archive.entries().len() {
            all.push(archive.inflate(at, &mut Work::default()).unwrap());
        }
    }
    for (at, pair) in bytes.windows(2).enumerate() {
        if pair[0] == 0x78 && matches!(pair[1], 0x01 | 0x5e | 0x9c | 0xda) {
            let mut out = Vec::new();
            if flate2::read::ZlibDecoder::new(&bytes[at..]).read_to_end(&mut out).is_ok() {
                all.push(out);
            }
        }
    }
    all
}

/// Whether `text` stands anywhere in `bytes`, unpacked.
fn holds(bytes: &[u8], text: &str) -> bool {
    unpacked(bytes).iter().any(|part| part.windows(text.len()).any(|window| window == text.as_bytes()))
}

#[test]
fn bpmnkeep_v18_the_open_and_the_inspect_name_the_namespaces_and_no_value() {
    let dir = Dir::new();
    let (mut s, opened) = told(&dir, FILE);
    let settings = inspected(&mut s);
    assert_eq!(settings["holders"], 4, "{settings}");
    assert_eq!(sorted(&settings["namespaces"]), ["urn:example:acme", "urn:example:beta"]);
    assert_eq!(settings["programs"], 1, "both are of `example` by the word after `urn:`: {settings}");
    assert!(settings["bytes"].as_u64().unwrap() > 0, "{settings}");
    let inspect = run(&mut s, "document.inspect", json!({})).to_string();
    let journal = format!("{:?}", s.journal());
    for said in [opened.to_string(), inspect, journal] {
        for value in [SECRET, "Engine 8", "orders", "set by the team"] {
            assert!(!said.contains(value), "{value} is told: {said}");
        }
    }
}

#[test]
fn bpmnkeep_v18_no_other_export_holds_a_setting() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, FILE);
    assert_eq!(inspected(&mut s)["holders"], 4, "the drawing that is exported holds settings");
    let mut written = Vec::new();
    for name in ["a.svg", "a.pdf", "a.png", "a.html", "a.drawio", "a.excalidraw", "a.pptx", "a.mmd"] {
        run(&mut s, "file.export", json!({"path": dir.path(name)}));
        written.push(name);
    }
    run(&mut s, "file.export", json!({"path": dir.path("b.bpmn"), "details": false}));
    run(&mut s, "report.export", json!({"report": "inventory", "scope": "all", "path": dir.path("r.csv")}));
    run(&mut s, "process.document", json!({"path": dir.path("p.html")}));
    run(&mut s, "process.document", json!({"path": dir.path("p.pdf")}));
    written.extend(["b.bpmn", "r.csv", "p.html", "p.pdf"]);
    for name in written {
        let bytes = dir.read(name);
        for text in [SECRET, "acme:"] {
            assert!(!holds(&bytes, text), "{name} holds {text}");
            if name.ends_with(".pdf") {
                assert!(!readback::Words::of(&bytes).text().contains(text), "{name} shows {text}");
            }
        }
    }
}

#[test]
fn bpmnkeep_v19_the_command_takes_every_setting_out_in_one_step() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, FILE);
    let there = (rows(doc(&s)), doc(&s).diacraft_child_as_given("bpmn_settings").cloned());
    assert_eq!(there.0, 4);
    assert_eq!(run(&mut s, REMOVE, json!({})), json!({"holders": 4}));
    assert_eq!((rows(doc(&s)), doc(&s).diacraft_child_as_given("bpmn_settings")), (0, None));
    assert_eq!(inspected(&mut s), Value::Null);
    let history = s.history().unwrap();
    assert_eq!((history.undo_len(), history.next_undo_label()), (1, Some("Remove Settings of Other Programs")));
    for name in ["a.diacraft", "a.vsdx", "a.odg"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert!(!holds(&dir.read(name), SECRET), "{name}");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((rows(doc(&s)), doc(&s).diacraft_child_as_given("bpmn_settings").cloned()), there);
    for name in ["b.diacraft", "b.vsdx", "b.odg"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert!(holds(&dir.read(name), SECRET), "{name}: the search finds what is there");
    }
}

#[test]
fn a_drawing_without_settings_refuses_the_command_in_words() {
    let mut s = crate::blank_session();
    let before = snapshot(&s);
    let refused = s.execute(REMOVE, &json!({})).unwrap_err().to_string();
    assert!(refused.contains("This drawing holds none."), "{refused}");
    assert_eq!(snapshot(&s), before);
    assert_eq!(inspected(&mut s), Value::Null);
}

#[test]
fn entries_that_no_element_names_are_not_told_and_go_all_the_same() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, &a_task_with(&["urn:acme:tool".to_owned()]));
    let task = doc(&s).page(1).unwrap().shapes.iter().next().unwrap().id;
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [task]}));
    assert_eq!(inspected(&mut s), Value::Null, "no element holds them");
    assert!(doc(&s).diacraft_child_as_given("bpmn_settings").is_some(), "the entry stays in the drawing until a save");
    assert_eq!(run(&mut s, REMOVE, json!({})), json!({"holders": 0}));
    assert_eq!(doc(&s).diacraft_child_as_given("bpmn_settings"), None);
}

#[test]
fn the_list_has_twenty_namespaces_and_the_programs_are_all_counted() {
    let dir = Dir::new();
    let namespaces: Vec<String> = (0..25).map(|at| format!("http://p{at}.example/schema")).collect();
    let (mut s, _) = told(&dir, &a_task_with(&namespaces));
    let settings = inspected(&mut s);
    assert_eq!((settings["holders"].as_u64(), settings["programs"].as_u64()), (Some(1), Some(25)), "{settings}");
    assert_eq!(settings["namespaces"].as_array().unwrap().len(), 20, "{settings}");
}

#[test]
fn two_addresses_of_one_host_are_one_program_and_a_password_is_not_listed() {
    let dir = Dir::new();
    let namespaces = ["http://acme.example/schema/1.0", "http://user:pa55word@www.acme.example/schema/2.0"].map(str::to_owned);
    let (mut s, _) = told(&dir, &a_task_with(&namespaces));
    let settings = inspected(&mut s);
    assert_eq!(settings["programs"], 1, "{settings}");
    assert_eq!(sorted(&settings["namespaces"]), ["http://acme.example/schema/1.0", "http://www.acme.example/schema/2.0"]);
    assert!(!settings.to_string().contains("pa55word"), "{settings}");
}

#[test]
fn a_hostile_namespace_is_cut_and_its_marks_are_codes() {
    let dir = Dir::new();
    let namespace = format!("urn:<b>\u{202e}\n{}", "a".repeat(300));
    let (mut s, _) = told(&dir, &a_task_with(std::slice::from_ref(&namespace)));
    let settings = inspected(&mut s);
    let listed = sorted(&settings["namespaces"]).remove(0);
    assert!(listed.starts_with("urn:<b>") && listed.ends_with('…'), "{listed}");
    for name in [listed, said_name(&namespace)] {
        assert!(!name.contains('\u{202e}') && !name.contains('\n'), "{name:?}");
        assert!(name.chars().count() <= 121, "{name}");
    }
    run(&mut s, "process.document", json!({"path": dir.path("p.html")}));
    let page = String::from_utf8(dir.read("p.html")).unwrap();
    assert!(!page.contains("aaaaaaaaaa"), "the web page says nothing of the namespace");
}

#[test]
fn said_name_gives_the_host_the_word_after_urn_or_the_whole_namespace() {
    for (namespace, name) in [
        ("http://acme.example/schema/1.0", "acme.example"),
        ("HTTPS://www.Acme.Example:8443/x?y=1#z", "acme.example"),
        ("http://user:s3cret@acme.example/x", "acme.example"),
        ("http://[2001:db8::1]:80/x", "[2001:db8::1]"),
        ("urn:acme:tool", "acme"),
        ("URN:acme", "acme"),
        ("ftp://user:s3cret@files.example/x", "ftp://files.example/x"),
        ("acme-settings", "acme-settings"),
        ("urn:", "urn:"),
        ("http://", "http://"),
        ("", "no namespace"),
    ] {
        assert_eq!(said_name(namespace), name, "{namespace:?}");
    }
}

/// The file: that of V1 with a setting of another program on the date of its timer.
fn zoned() -> String {
    let date = r#"<bpmn:timeDate xsi:type="bpmn:tFormalExpression">"#;
    let zoned = r#"<bpmn:timeDate xmlns:acme="urn:example:acme" acme:zone="UTC" xsi:type="bpmn:tFormalExpression">"#;
    assert_eq!(V1.matches(date).count(), 1);
    V1.replacen(date, zoned, 1)
}

/// How many elements `document.inspect` says hold technical details, and settings.
fn holding(s: &mut Session) -> (u64, u64) {
    let info = run(s, "document.inspect", json!({}));
    let count = |field: &str| info[field]["holders"].as_u64().unwrap_or(0);
    (count("bpmn_details"), count("bpmn_settings"))
}

/// The text of the BPMN file that the command `command` with `params` writes under `name`.
fn written(s: &mut Session, dir: &Dir, command: &str, name: &str, mut params: Value) -> String {
    params["path"] = json!(dir.path(name));
    run(s, command, params);
    String::from_utf8(dir.read(name)).unwrap()
}

#[test]
fn bpmndet_v20_the_inspect_counts_the_holders_of_details_and_no_value() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, V1);
    assert_eq!(holding(&mut s), (7, 0));
    let said = run(&mut s, "document.inspect", json!({}));
    assert!(said["bpmn_details"]["bytes"].as_u64().unwrap() > 0, "{said}");
    for text in HIDDEN.iter().chain(&["2027", "total"]) {
        assert!(!said.to_string().contains(text), "{text} is told: {said}");
    }
}

#[test]
fn bpmndet_v20_the_command_takes_every_detail_out_in_one_step() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, V1);
    assert_eq!(run(&mut s, REMOVE_DETAILS, json!({})), json!({"holders": 7}));
    assert_eq!(holding(&mut s), (0, 0));
    let history = s.history().unwrap();
    assert_eq!((history.undo_len(), history.next_undo_label()), (1, Some("Remove Technical Details of BPMN Files")));
    let file = written(&mut s, &dir, "file.save_as", "a.bpmn", json!({}));
    for text in HIDDEN {
        assert!(!file.contains(text), "{text}: {file}");
    }
    // The name that the file gave the process was a detail: without it the process has the name of its page.
    assert!(file.contains(r#"<bpmn:process id="Proc" name="Page-1" isExecutable="false">"#), "{file}");
    assert!(!file.contains("Ship an order"), "{file}");
    for name in ["a.diacraft", "a.vsdx"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        for text in HIDDEN {
            assert!(!holds(&dir.read(name), text), "{name} holds {text}");
        }
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(holding(&mut s), (7, 0));
    let file = written(&mut s, &dir, "file.save_as", "b.bpmn", json!({}));
    assert!(file.contains("2027-03-01") && file.contains("total &gt; 100"), "{file}");
}

#[test]
fn bpmndet_v20_with_none_the_command_makes_no_step() {
    let mut s = crate::blank_session();
    // The call has its place in the journal all the same.
    let quiet = |s: &Session| Snapshot { journal: Vec::new(), ..snapshot(s) };
    let before = quiet(&s);
    assert_eq!(run(&mut s, REMOVE_DETAILS, json!({})), json!({"holders": 0}));
    assert_eq!(quiet(&s), before);
}

/// A setting inside a detail goes with the settings, and the detail stays.
#[test]
fn bpmndet_v20_the_command_for_settings_takes_the_one_in_a_detail_and_leaves_the_detail() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, &zoned());
    assert_eq!(holding(&mut s), (7, 1));
    assert_eq!(run(&mut s, REMOVE, json!({})), json!({"holders": 1}));
    assert_eq!(holding(&mut s), (7, 0));
    let file = written(&mut s, &dir, "file.save_as", "a.bpmn", json!({}));
    assert!(file.contains("2027-03-01") && !file.contains("UTC"), "{file}");
}

#[test]
fn bpmndet_v20_both_go_in_one_step_and_one_undo_brings_both_back() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, &zoned());
    assert_eq!(run(&mut s, REMOVE, json!({"details": true})), json!({"holders": 1, "details": 7}));
    assert_eq!(holding(&mut s), (0, 0));
    assert_eq!(s.history().unwrap().undo_len(), 1);
    let file = written(&mut s, &dir, "file.save_as", "a.bpmn", json!({}));
    assert!(!file.contains("UTC") && HIDDEN.iter().all(|text| !file.contains(text)), "{file}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(holding(&mut s), (7, 1));
}

/// The step is called after what went: details alone are not settings.
#[test]
fn bpmndet_v20_details_alone_are_taken_out_under_their_own_name() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, V1);
    assert_eq!(run(&mut s, REMOVE, json!({"details": true})), json!({"holders": 0, "details": 7}));
    let history = s.history().unwrap();
    assert_eq!((history.undo_len(), history.next_undo_label()), (1, Some("Remove Technical Details of BPMN Files")));
}

#[test]
fn bpmndet_v20_an_export_without_details_keeps_the_details_and_no_setting_inside_them() {
    let dir = Dir::new();
    let (mut s, _) = told(&dir, &zoned());
    let whole = written(&mut s, &dir, "file.save_as", "a.bpmn", json!({}));
    assert!(whole.contains(r#"acme:zone="UTC""#), "{whole}");
    let less = written(&mut s, &dir, "file.export", "b.bpmn", json!({"details": false}));
    assert!(less.contains("2027-03-01") && !less.contains("UTC"), "{less}");
}
