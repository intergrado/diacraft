//! A detail is text, and nothing is done with it: no address in one is asked for, no file that one names is opened, and none is told.

use std::fs::{File, FileTimes};
use std::net::TcpListener;
use std::sync::Mutex;
use std::time::SystemTime;

use serde_json::json;

use super::whole;
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::details::{left, noted, open, shape_of};
use crate::run;
use crate::support::native_common::Dir;

static LINES: Lines = Lines(Mutex::new(String::new()));

/// Every line that is logged.
struct Lines(Mutex<String>);

impl log::Log for Lines {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        self.0.lock().unwrap().push_str(&format!("{}\n", record.args()));
    }

    fn flush(&self) {}
}

/// A file whose script, import and service tasks name addresses, with a data type and an extension that name addresses too. `address` is where somebody listens, and `named` a file of this machine.
fn v19(address: &str, named: &str) -> String {
    format!(
        concat!(
            r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:x="{0}/words" id="Defs" targetNamespace="http://example.com/pay" typeLanguage="{0}/types" expressionLanguage="{0}/language">"#,
            r#"<import namespace="{0}/words" location="{0}/x.xsd" importType="http://www.w3.org/2001/XMLSchema"/><extension definition="x:s3cret" mustUnderstand="true"/>"#,
            r#"<itemDefinition id="Item" structureRef="x:s3cret"/><message id="Msg" name="s3cret" itemRef="Item"/>"#,
            r#"<process id="P"><startEvent id="S"><messageEventDefinition messageRef="Msg"/></startEvent>"#,
            r#"<scriptTask id="R" name="Run" scriptFormat="s3cret"><script>exit(1)</script></scriptTask>"#,
            r#"<serviceTask id="T" name="Call" implementation="file://{1}"/><serviceTask id="U" name="Ask" implementation="{0}/service"/>"#,
            r#"<intermediateCatchEvent id="W" name="Wait"><timerEventDefinition><timeDate>not a date</timeDate></timerEventDefinition></intermediateCatchEvent>"#,
            r#"<sequenceFlow id="F" sourceRef="S" targetRef="R"/></process></definitions>"#
        ),
        address, named
    )
}

#[test]
fn bpmndet_v19_nothing_is_done_with_a_detail_and_nobody_is_told_what_it_says() {
    log::set_logger(&LINES).unwrap();
    log::set_max_level(log::LevelFilter::Trace);
    // Whoever asks for an address is counted here, and whoever reads the file changes the time of its last reading, where the system keeps one.
    let asked = TcpListener::bind("127.0.0.1:0").unwrap();
    asked.set_nonblocking(true).unwrap();
    let dir = Dir::new();
    let named = dir.write("named.txt", b"what the file says");
    let before = SystemTime::UNIX_EPOCH;
    File::options().write(true).open(&named).unwrap().set_times(FileTimes::new().set_accessed(before)).unwrap();
    let address = format!("http://{}", asked.local_addr().unwrap());

    let (mut s, told) = open(&dir, &v19(&address, &named));
    assert_eq!(noted(&told, "imported", "bpmn_details_left_out"), None, "{told}");
    let mut said = vec![told.to_string()];
    let mut shown = Vec::new();
    for name in ["page.svg", "page.html", "page.png", "page.pdf", "page.excalidraw"] {
        said.push(run(&mut s, "file.export", json!({"path": dir.path(name)})).to_string());
        shown.push(String::from_utf8_lossy(&dir.read(name)).into_owned());
    }
    // The drawing's own file is the last of these, for an export never writes into that.
    for name in ["a.bpmn", "a.diacraft", "a.vsdx", "a.odg"] {
        said.push(run(&mut s, "file.save_as", json!({"path": dir.path(name), "force": true})).to_string());
    }
    said.push(run(&mut s, "document.inspect", json!({})).to_string());
    said.push(run(&mut s, "document.list", json!({})).to_string());
    // A service that is a person's now has no address, which the summary counts.
    let file = whole(&mut s);
    let task = shape_of(doc(&s), 1, "T");
    run(&mut s, "shapedata.set", json!({"id": task, "row": "BpmnTaskType", "value": "User"}));
    let answer = run(&mut s, "file.export", json!({"path": dir.path("less.bpmn")}));
    assert_eq!(left(&answer), Some((1, vec!["Call".to_owned()])));
    said.push(answer.to_string());
    let refusal = s.execute("file.export", &json!({"path": dir.path("a.bpmn")})).unwrap_err().to_string();
    assert!(refusal.contains("1 technical detail"), "{refusal}");
    said.push(refusal);

    for detail in ["<bpmn:script>exit(1)</bpmn:script>", &format!("{address}/x.xsd"), &format!("file://{named}"), ">not a date<", "s3cret"] {
        assert!(file.contains(detail), "{detail}: {file}");
    }
    said.push(LINES.0.lock().unwrap().clone());
    for text in said.iter().chain(&shown) {
        for value in ["exit(1)", &address, "x.xsd", "not a date", "s3cret", "what the file says", "file://"] {
            assert!(!text.contains(value), "{value} is told: {text}");
        }
    }
    assert!(asked.accept().is_err(), "somebody asked for an address");
    assert_eq!(std::fs::metadata(&named).unwrap().accessed().unwrap(), before, "somebody read the file");
}
