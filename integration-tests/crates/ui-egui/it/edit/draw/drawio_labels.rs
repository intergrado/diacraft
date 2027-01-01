//! The Delete key on a connector of an opened draw.io drawing takes the labels that are shapes of their own with it, and Ctrl+Z brings the picture back.

use diacraft_engine::Session;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::edit::scene::Scene;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::key;
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, fast_window, run_command};

/// Two boxes and a connector that says "main" with the labels "one" and "two", each a shape of its own.
fn file() -> Vec<u8> {
    let vertex = |id: &str, x: f64, y: f64| {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"100\" height=\"50\" as=\"geometry\"/></mxCell>"
        )
    };
    let label = |id: &str, value: &str, x: f64| {
        format!(
            "<mxCell id=\"{id}\" value=\"{value}\" style=\"edgeLabel;html=1;resizable=0;points=[];\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"{x}\" y=\"10\" relative=\"1\" as=\"geometry\"><mxPoint as=\"offset\"/></mxGeometry></mxCell>"
        )
    };
    let edge = "<mxCell id=\"e\" value=\"main\" style=\"\" edge=\"1\" parent=\"1\" source=\"p\" target=\"q\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>";
    let cells = [vertex("p", 100.0, 100.0), vertex("q", 500.0, 300.0), edge.to_owned(), label("a", "one", -0.5), label("b", "two", 0.5)].concat();
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    mxfile(&[page]).into_bytes()
}

/// The `ID`s of the shapes of the picture of the page.
fn picture(w: &Window) -> Vec<u32> {
    let session = w.state().session();
    let doc = session.document().expect("a drawing");
    let scene = Scene::build(doc, doc.pages.get(0).unwrap().id, session.revision()).unwrap();
    scene.items.iter().map(|item| item.id).collect()
}

#[test]
fn the_delete_key_on_a_connector_takes_its_labels_and_ctrl_z_brings_them_back() {
    let dir = TempDir::new("drawio-labels");
    let path = fixture::write(dir.path(), "labels.drawio", &file());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    let before = picture(&w);
    assert_eq!(before.len(), 5, "two boxes, the connector and two labels");
    let doc = w.state().session().document().unwrap();
    let connector = doc.page(1).unwrap().shapes.iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("a connector").id;
    run_command(&mut w, "edit.select", json!({"ids": [connector]}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(picture(&w).len(), 2, "the two boxes are left: {:?}", picture(&w));
    key(&mut w, Key::Z, Modifiers::COMMAND);
    assert_eq!(picture(&w), before);
}
