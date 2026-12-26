//! What the window says of a flow that BPMN forbids: a program on the control channel is given the error's fields, and a person is always refused (`docs/commands/connectors.md`).

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};

use diacraft_testkit::fixtures::blank_session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{ControlRequest, DiacraftApp};
use serde_json::{Map, Value, json};

use crate::support::{Window, call, window};

/// The `engine.execute` that runs `command`, in the drawing in front or in the one with the number `drawing`.
fn execute(command: &str, params: Value, drawing: Option<u32>) -> Value {
    let mut request = json!({"command": command, "params": params});
    if let Some(drawing) = drawing {
        request["drawing"] = json!(drawing);
    }
    request
}

/// The answer to `request` and what the caller's ticket holds of the error once the answer is there.
fn asked(window: &mut Window, tx: &Sender<ControlRequest>, request: Value) -> (Result<Value, String>, Map<String, Value>) {
    let (request, answer) = ControlRequest::new("engine.execute", request);
    let ticket = request.ticket();
    tx.send(request).unwrap();
    for _ in 0..20 {
        window.step();
        if let Ok(reply) = answer.try_recv() {
            return (reply, ticket.error_fields());
        }
    }
    panic!("not answered in 20 frames")
}

/// In front and behind: a flow out of an end event is refused, and the caller has the words and the fields.
#[test]
fn a_program_on_the_channel_is_given_the_fields_of_a_refused_flow() {
    let (tx, inbox) = channel();
    let mut window = window(DiacraftApp::new(blank_session(), Some(inbox)).with_inline_pictures(bundled_drawer()), [900.0, 600.0]);
    window.state_mut().open_behind(blank_session()).unwrap();
    for drawing in [None, Some(2)] {
        let put = json!({"master": "bpmn.end-event", "stencil": "bpmn", "page": 1, "x": 2, "y": 4});
        let end = call(&mut window, &tx, "engine.execute", execute("shape.drop", put, drawing)).unwrap()["id"].clone();
        let draw = |context: &str| json!({"from": {"id": end}, "to": {"x": 6, "y": 4}, "page": 1, "context": context});
        let (reply, fields) = asked(&mut window, &tx, execute("connector.add", draw("tool"), drawing));
        assert!(reply.unwrap_err().contains("No sequence flow leaves an end event."), "{drawing:?}");
        assert_eq!(Value::Object(fields), json!({"reason": "out_of_end", "kind": "sequence", "from": end, "to": null}), "{drawing:?}");
        // An error that is its words alone leaves no fields, and neither does a command that works.
        let (reply, fields) = asked(&mut window, &tx, execute("connector.add", draw("no such context"), drawing));
        assert!(reply.is_err() && fields.is_empty(), "{drawing:?}: {fields:?}");
        let (reply, fields) = asked(&mut window, &tx, execute("connector.add", draw("flowchart"), drawing));
        assert!(reply.is_ok() && fields.is_empty(), "{drawing:?}: {reply:?}");
    }
}

/// The source files under `dir`.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// The parameter that lets a program draw what BPMN forbids is for programs: nothing a person does in the window sends it.
#[test]
fn no_part_of_the_window_turns_the_check_off() {
    let mut paths = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut paths);
    assert!(paths.iter().any(|path| path.ends_with("app.rs")), "the scan sees the window's files: {paths:?}");
    let naming: Vec<&PathBuf> = paths.iter().filter(|path| std::fs::read_to_string(path).unwrap().contains("bpmn_check")).collect();
    assert!(naming.is_empty(), "{naming:?}");
}
