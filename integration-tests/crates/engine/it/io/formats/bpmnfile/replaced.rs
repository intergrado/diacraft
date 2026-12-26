//! The question before a save or an export takes from a fuller BPMN file of the drawing's model what the drawing was not given.
//! The elements of the drawing are made by the test, in the place of the reading of the drawing (`write::seams`), and the drawing keeps the id of its first process as `Proc`.

mod roles;

use diacraft_bpmn::write::model::{File, Key};
use diacraft_doc::Document;
use diacraft_engine::bpmnfile::write::seams::with_elements;
use diacraft_engine::bpmnfile::written::Told;
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use super::details::{V1, shape_of};
use super::save::{rectangle, session, tasks};
use super::settings::opening::{FILE, shapes};
use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The list of the lines of the file. The date of its timer is a technical detail, which the drawing keeps and a save has again.
const V26_LINES: [&str; 1] = ["1 element that no diagram shows"];

fn keeping_proc(doc: &Document, asked: &[u32], told: &mut Told) -> File {
    let mut file = tasks(doc, asked, told);
    if let Some(first) = asked.first() {
        file.kept.push((Key::PageProcess(*first), "Proc".into()));
    }
    file
}

fn standing<T>(run: impl FnOnce() -> T) -> T {
    with_elements(keeping_proc, run)
}

/// A model of one process `process` with what `body` holds, shown by a diagram as `shapes`.
fn model(process: &str, attributes: &str, body: &str, shapes: &[&str]) -> String {
    let shapes: String = shapes
        .iter()
        .map(|id| format!(r#"<d:BPMNShape id="S{id}" bpmnElement="{id}"><c:Bounds x="0" y="0" width="100" height="80"/></d:BPMNShape>"#))
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:o="urn:other" id="Df" targetNamespace="urn:t"><process id="{process}" {attributes}>{body}</process><d:BPMNDiagram id="Dg"><d:BPMNPlane id="Pl" bpmnElement="{process}">{shapes}</d:BPMNPlane></d:BPMNDiagram></definitions>"#
    )
}

/// The file of V26: a task with a foreign attribute, a timer with a date, and a task that no diagram shows.
fn v26() -> String {
    let body = r#"<task id="t" o:color="red"/><startEvent id="s"><timerEventDefinition><timeDate>2027-01-01</timeDate></timerEventDefinition></startEvent><task id="u"/>"#;
    model("Proc", r#"name="Proc""#, body, &["t", "s"])
}

/// A file of the model `Proc` with one technical detail and nothing else the drawing lacks.
fn one_detail(process: &str) -> String {
    model(process, r#"isExecutable="true""#, r#"<task id="t"/>"#, &["t"])
}

fn put(dir: &Dir, name: &str, text: &str) -> String {
    let path = dir.path(name);
    std::fs::write(&path, text).unwrap();
    path
}

fn bytes(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

/// The words over the list, the list, and the whole refusal of a command that refused for what the file holds.
fn refused(s: &mut Session, command: &str, params: Value) -> (String, Vec<String>, String) {
    match standing(|| s.execute(command, &params)) {
        Err(EngineError::RemovesUnread { words, lines, msg, .. }) => (words, lines, msg),
        other => panic!("{command} was to refuse for what the file holds: {other:?}"),
    }
}

#[test]
fn v26_a_save_over_a_fuller_file_of_the_model_is_refused_with_its_list_and_the_file_stays() {
    let dir = Dir::new();
    let path = put(&dir, "m.bpmn", &v26());
    let mut s = blank_session();
    diacraft_engine::measure::use_bundled_fonts();
    run(&mut s, "file.open", json!({ "path": path }));
    let (words, lines, msg) = refused(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(words, "m.bpmn holds things that DiaCraft did not open, and this save would remove them:");
    assert_eq!(lines, V26_LINES);
    assert_eq!(msg, format!("{words} {}. Give another name, or say drop_unread: true.", V26_LINES.join("; ")));
    assert_eq!(bytes(&path), v26().into_bytes(), "nothing is written");
    assert!(s.path().is_none(), "the drawing has no file");

    standing(|| run(&mut s, "file.save_as", json!({ "path": path, "drop_unread": true })));
    assert_ne!(bytes(&path), v26().into_bytes());
    // The file is now the drawing's own, and a Save asks nothing.
    standing(|| run(&mut s, "file.save", json!({})));
}

#[test]
fn v26_the_drawing_opened_again_from_its_own_format_asks_again() {
    let dir = Dir::new();
    let path = put(&dir, "m.bpmn", &v26());
    let own = dir.path("m.diacraft");
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    run(&mut s, "file.open", json!({ "path": path }));
    standing(|| run(&mut s, "file.save_as", json!({ "path": own })));
    let mut again = blank_session();
    run(&mut again, "file.open", json!({ "path": own }));
    for command in ["file.export", "file.save_as", "file.check_compatibility"] {
        let (_, lines, _) = refused(&mut again, command, json!({ "path": path }));
        assert_eq!(lines, V26_LINES, "{command}");
    }
    assert_eq!(bytes(&path), v26().into_bytes());
    standing(|| run(&mut again, "file.check_compatibility", json!({ "path": path, "drop_unread": true })));
    assert_eq!(bytes(&path), v26().into_bytes(), "a check writes no file");
    standing(|| run(&mut again, "file.export", json!({ "path": path, "drop_unread": true })));
    assert_ne!(bytes(&path), v26().into_bytes());
}

#[test]
fn a_file_of_another_model_is_replaced_as_any_file_is() {
    let dir = Dir::new();
    let path = put(&dir, "n.bpmn", &one_detail("Other"));
    let mut s = session();
    standing(|| run(&mut s, "file.save_as", json!({ "path": path })));
    assert_ne!(bytes(&path), one_detail("Other").into_bytes());
}

/// Two unrelated files of one program may both call their process `Process_1`, and the question comes all the same, saying what the file holds.
#[test]
fn a_file_whose_process_has_the_same_id_is_asked_about() {
    let dir = Dir::new();
    let path = put(&dir, "n.bpmn", &one_detail("Proc"));
    let mut s = session();
    let (_, lines, _) = refused(&mut s, "file.export", json!({ "path": path }));
    assert_eq!(lines, ["1 technical detail"]);
}

/// A file that is damaged, no model, or past a limit of the reader cannot be read, and is replaced.
#[test]
fn a_file_that_cannot_be_read_is_replaced() {
    let dir = Dir::new();
    let too_large = format!("{}{}", one_detail("Proc"), " ".repeat(17 << 20));
    // Elements nested past the depth the reader takes, 16 MiB of them.
    let bomb =
        format!(r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="Proc">{}"#, "<a>".repeat((16 << 20) / 3 - 100));
    let cases = [("damaged.bpmn", "<definitions".to_owned()), ("text.bpmn", "no model".to_owned()), ("large.bpmn", too_large), ("bomb.bpmn", bomb)];
    for (name, text) in cases {
        let path = put(&dir, name, &text);
        let mut s = session();
        standing(|| run(&mut s, "file.export", json!({ "path": path })));
        assert_ne!(bytes(&path), text.into_bytes(), "{name}");
    }
}

/// A file that another program changed between two saves is the changed-file question's, and not this one.
#[test]
fn a_change_made_by_another_program_is_asked_about_by_the_changed_file_question_alone() {
    let dir = Dir::new();
    let path = dir.path("own.bpmn");
    let mut s = session();
    standing(|| run(&mut s, "file.save_as", json!({ "path": path })));
    let fuller = String::from_utf8(bytes(&path)).unwrap().replace(r#"isExecutable="false""#, r#"isExecutable="true""#);
    std::fs::write(&path, &fuller).unwrap();
    rectangle(&mut s, 1, 3.0, "Ship");
    let changed = standing(|| s.execute("file.save", &json!({})));
    assert!(matches!(changed, Err(EngineError::ChangedOnDisk { .. })), "{changed:?}");
    assert_eq!(bytes(&path), fuller.into_bytes());
    standing(|| run(&mut s, "file.save", json!({ "force": true })));
    // Nor does a Save As onto the drawing's own file ask.
    std::fs::write(&path, String::from_utf8(bytes(&path)).unwrap().replace(r#"isExecutable="false""#, r#"isExecutable="true""#)).unwrap();
    standing(|| run(&mut s, "file.save_as", json!({ "path": path, "force": true })));
}

/// `text` with `new` in the place of `old`, which stands in it once.
#[track_caller]
fn once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old} in {text}");
    text.replacen(old, new, 1)
}

/// The file with another program's settings, with the date of a timer in an event `X`.
fn v1_with_a_timer() -> String {
    let event = r#"<bpmn:startEvent id="X"><bpmn:timerEventDefinition><bpmn:timeDate>2027-01-01</bpmn:timeDate></bpmn:timerEventDefinition></bpmn:startEvent>"#;
    let shape = r#"<bpmndi:BPMNShape id="X_1" bpmnElement="X"><dc:Bounds x="100" y="300" width="36" height="36"/></bpmndi:BPMNShape>"#;
    let file = once(FILE, r#"<bpmn:startEvent id="S"/>"#, &format!(r#"<bpmn:startEvent id="S"/>{event}"#));
    once(&file, "</bpmndi:BPMNPlane>", &format!("{shape}</bpmndi:BPMNPlane>"))
}

/// A session with the BPMN file `text` of `dir` open. → it and the path.
fn opened_model(dir: &Dir, text: &str) -> (Session, String) {
    diacraft_engine::measure::use_bundled_fonts();
    let path = put(dir, "m.bpmn", text);
    let mut s = blank_session();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, path)
}

/// The list of the refusal of a command that refused for what the file holds.
fn asked(s: &mut Session, command: &str, params: Value) -> Vec<String> {
    match s.execute(command, &params) {
        Err(EngineError::RemovesUnread { lines, .. }) => lines,
        other => panic!("{command} was to refuse for what the file holds: {other:?}"),
    }
}

/// A file that is opened and saved to its own name raises no question for the settings that came through, nor for the date of a timer, which the drawing holds too.
#[test]
fn v16_a_save_over_its_own_file_writes_the_timer_and_asks_nothing() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, &v1_with_a_timer());
    run(&mut s, "file.save_as", json!({ "path": path }));
    assert!(String::from_utf8(bytes(&path)).unwrap().contains("2027-01-01"));
}

#[test]
fn v16_without_the_timer_the_file_is_written_at_once() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, FILE);
    run(&mut s, "file.save_as", json!({ "path": path }));
    assert_ne!(bytes(&path), FILE.as_bytes());
}

#[test]
fn v16_a_setting_that_another_program_put_in_since_is_asked_about() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, FILE);
    let own = dir.path("m.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    run(&mut s, "file.save_as", json!({ "path": own }));
    let written = String::from_utf8(bytes(&path)).unwrap();
    let changed = once(&written, r#"<acme:retry times="3"/>"#, r#"<acme:retry times="3"/><acme:extra/>"#);
    std::fs::write(&path, &changed).unwrap();
    let mut again = blank_session();
    run(&mut again, "file.open", json!({ "path": own }));
    assert_eq!(asked(&mut again, "file.export", json!({ "path": path })), ["settings of another program: urn:example:acme"]);
    assert_eq!(bytes(&path), changed.into_bytes(), "nothing is written");
}

#[test]
fn v16_the_settings_of_a_task_that_was_deleted_are_not_asked_about() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, FILE);
    let [_, task, _] = shapes(doc(&s), ["S", "T", "F"]);
    run(&mut s, "shape.delete", json!({ "page": 1, "ids": [task] }));
    run(&mut s, "file.export", json!({ "path": path }));
    assert!(!String::from_utf8(bytes(&path)).unwrap().contains("s3cret"));
}

#[test]
fn v16_an_export_without_details_names_every_program_of_the_file() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, FILE);
    let lines = asked(&mut s, "file.export", json!({ "path": path, "details": false }));
    assert_eq!(lines, ["settings of 2 other programs: urn:example:acme, urn:example:beta"]);
    assert_eq!(bytes(&path), FILE.as_bytes(), "nothing is written");
}

/// The file: an import, a timer with a date, what `more` holds in the process and what `inner` holds in its lane. Its diagram shows the elements `drawn` too.
fn v15(more: &str, inner: &str, drawn: &[&str]) -> String {
    let lane = format!(r#"<lane id="L"><flowNodeRef>s</flowNodeRef><flowNodeRef>t</flowNodeRef>{inner}</lane>"#);
    let event = r#"<startEvent id="s"><timerEventDefinition><timeDate>2027-01-01</timeDate></timerEventDefinition></startEvent>"#;
    let body = format!(r#"<laneSet id="Ls">{lane}</laneSet>{event}<task id="t"/>{more}"#);
    let file = model("Proc", r#"name="Proc""#, &body, &[&["L", "s", "t"][..], drawn].concat());
    let import = r#"<import namespace="urn:types" location="types.xsd" importType="http://www.w3.org/2001/XMLSchema"/>"#;
    once(&file, "<process ", &format!("{import}<process "))
}

/// An import and a date are written again and not asked about. A task that no diagram shows and a lane within a lane are not kept.
#[test]
fn v15_only_what_the_new_file_lacks_is_said() {
    let dir = Dir::new();
    let file = v15(r#"<task id="u"/>"#, r#"<childLaneSet id="Cs"><lane id="n"><flowNodeRef>t</flowNodeRef></lane></childLaneSet>"#, &["n"]);
    let (mut s, path) = opened_model(&dir, &file);
    let lines = asked(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(lines, ["1 element that no diagram shows", "1 nested lane"]);
    assert_eq!(bytes(&path), file.into_bytes(), "nothing is written");
}

#[test]
fn v15_without_the_task_and_the_lane_the_file_is_written_at_once() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, &v15("", "", &[]));
    run(&mut s, "file.save_as", json!({ "path": path }));
    let written = String::from_utf8(bytes(&path)).unwrap();
    assert!(written.contains("2027-01-01") && written.contains("types.xsd"), "{written}");
}

#[test]
fn v15_an_event_made_a_message_event_loses_its_date_and_the_save_asks() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, V1);
    let wait = shape_of(doc(&s), 1, "W");
    run(&mut s, "shapedata.set", json!({ "id": wait, "row": "BpmnTriggerOrResult", "value": "Message" }));
    assert_eq!(asked(&mut s, "file.save_as", json!({ "path": path })), ["1 technical detail"]);
    assert_eq!(bytes(&path), V1.as_bytes(), "nothing is written");
}

#[test]
fn v15_the_details_of_a_deleted_event_are_not_asked_about() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, V1);
    let wait = shape_of(doc(&s), 1, "W");
    run(&mut s, "shape.delete", json!({ "page": 1, "ids": [wait] }));
    run(&mut s, "file.save_as", json!({ "path": path }));
    assert!(!String::from_utf8(bytes(&path)).unwrap().contains("2027-03-01"));
}

/// The name of a process is the drawing's once a person changed it.
#[test]
fn a_renamed_page_takes_no_detail_from_the_file() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, V1);
    run(&mut s, "page.rename", json!({ "id": 1, "name": "Another name" }));
    run(&mut s, "file.save_as", json!({ "path": path }));
    assert!(String::from_utf8(bytes(&path)).unwrap().contains(r#"name="Another name""#));
}

/// The word of a gateway follows its flows, so a save that says another one takes nothing.
#[test]
fn a_gateway_whose_word_followed_the_flows_is_not_asked_about() {
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, &once(V1, r#"gatewayDirection="Diverging""#, r#"gatewayDirection="Converging""#));
    run(&mut s, "file.save_as", json!({ "path": path }));
    let written = String::from_utf8(bytes(&path)).unwrap();
    assert!(written.contains(r#"gatewayDirection="Diverging""#), "{written}");
}
