//! The picture of a page through the MCP server of a running window: the real control channel on a free port, the server's tools, and a window that answers its frames.

use std::thread;
use std::time::{Duration, Instant};

use diacraft_desktop::control_server::Server;
use diacraft_engine::Session;
use diacraft_mcp::{Backend, ControlClient, serve_with};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui_kittest::Harness;
use serde_json::{Value, json};

/// How long the client may take before the test is given up as hung. No measure of cost.
const HANG: Duration = Duration::from_secs(300);

/// One `tools/call` through the server's own loop, on `backend`.
fn tool(backend: &mut Backend, name: &str, arguments: Value) -> Value {
    let message = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}});
    let mut out = Vec::new();
    serve_with(format!("{message}\n").as_bytes(), &mut out, backend).expect("the server ends at the end of its input");
    let reply: Value = serde_json::from_slice(&out).expect("one line of JSON");
    assert_eq!(reply["result"]["isError"], false, "{name}: {reply}");
    reply
}

/// The text of a reply, as the JSON it holds.
fn told(reply: &Value) -> Value {
    serde_json::from_str(reply["result"]["content"][0]["text"].as_str().expect("a text block")).expect("JSON")
}

/// A `command_run` that must work.
fn run(backend: &mut Backend, id: &str, params: Value) -> Value {
    told(&tool(backend, "command_run", json!({"id": id, "params": params})))
}

/// The state of the window that a picture must leave as it was: the page on view, the zoom and the selection; and the drawing's history.
fn kept(backend: &mut Backend) -> (Value, Value, Value, Value) {
    let ui = told(&tool(backend, "ui_inspect", json!({})))["ui"].clone();
    let history = told(&tool(backend, "doc_inspect", json!({})))["history"].clone();
    (ui["page"].clone(), ui["zoomPercent"].clone(), ui["selection"].clone(), history)
}

/// What the client does: a red box on page 1, the window on page 2 with a shape selected at 61 percent, then a picture of page 1.
fn client(port: u16) {
    let mut app = Backend::Remote(ControlClient::connect(&format!("127.0.0.1:{port}")).expect("the window answers"));
    run(&mut app, "file.new", json!({}));
    run(&mut app, "page.size", json!({"width": 8.5, "height": 11}));
    let red = run(&mut app, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.25, "y": 5.5}))["id"].clone();
    run(&mut app, "shape.format", json!({"ids": [red], "fill": "#ff0000", "page": 1}));
    let second = run(&mut app, "page.add", json!({}))["id"].clone();
    let other = run(&mut app, "shape.drop", json!({"master": "rectangle", "page": second, "x": 2, "y": 2}))["id"].clone();
    run(&mut app, "page.select", json!({"id": second}));
    run(&mut app, "edit.select", json!({"ids": [other]}));
    run(&mut app, "view.zoom", json!({"percent": 61}));

    let before = kept(&mut app);
    // The zoom is a number with a fraction, so it is compared as one.
    assert_eq!((&before.0, before.1.as_f64()), (&second, Some(61.0)), "the window is on page 2 at 61 percent: {before:?}");
    assert_eq!(before.2, json!([other]), "{before:?}");

    let reply = tool(&mut app, "page_picture", json!({"page": 1, "max_side": 256}));
    let answer = told(&reply);
    assert_eq!((&answer["page"]["id"], &answer["width"], &answer["height"]), (&json!(1), &json!(198), &json!(256)), "{answer}");
    assert_eq!(reply["result"]["content"][1]["mimeType"], "image/png");

    assert_eq!(kept(&mut app), before, "the window's page, zoom and selection and the history stay");
    // The picture is the app's own drawing of its page: the command answers the same bytes, and page 2 is another picture.
    let own = run(&mut app, "page.picture", json!({"page": 1, "max_side": 256}));
    assert_eq!(reply["result"]["content"][1]["data"], own["png"]);
    let other_page = run(&mut app, "page.picture", json!({"page": second, "max_side": 256}));
    assert_ne!(reply["result"]["content"][1]["data"], other_page["png"]);
}

#[test]
fn page_picture_answers_the_drawing_of_the_window_and_leaves_the_window_as_it_was() {
    let server = Server::bind(0).expect("a free port");
    let port = server.port();
    let mut window = Harness::builder().with_size([900.0, 600.0]).build_eframe(move |cc| {
        let inbox = server.spawn(cc.egui_ctx.clone()).expect("the control channel starts");
        DiacraftApp::new(Session::new(), Some(inbox)).with_inline_pictures(bundled_drawer())
    });
    let asked = thread::spawn(move || client(port));
    let started = Instant::now();
    while !asked.is_finished() {
        window.step();
        assert!(started.elapsed() < HANG, "the client did not finish");
        thread::sleep(Duration::from_millis(5));
    }
    if let Err(panic) = asked.join() {
        std::panic::resume_unwind(panic);
    }
}
