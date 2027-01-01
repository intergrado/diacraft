//! A draw.io page whose shapes stand right below the root, with no cell `0`, through `file.open`, a paste and every type a save writes. Every file
//! here is made in code.

use diacraft_engine::Session;
use diacraft_engine::external::Kind;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile, plain_page};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_paste::{codec, paste, shapes_of, words_of};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, run};

/// A box labelled `label` on the parent `p`.
fn vertex(id: &str, p: &str, label: &str, x: u32) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{label}\" style=\"rounded=0;whiteSpace=wrap;html=1;\" vertex=\"1\" parent=\"{p}\"><mxGeometry x=\"{x}\" y=\"40\" width=\"120\" height=\"60\" as=\"geometry\"/></mxCell>"
    )
}

/// The cells of the page of a program that names its root `1` and writes its shapes below it: two boxes and a connector between them.
fn below_cells() -> String {
    format!(
        "<mxCell id=\"1\"/>{}{}<mxCell id=\"4\" style=\"endArrow=classic;\" edge=\"1\" parent=\"1\" source=\"2\" target=\"3\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>",
        vertex("2", "1", "Alpha", 40),
        vertex("3", "1", "Beta", 240)
    )
}

/// A file of one page that holds [`below_cells`] and nothing else (the testkit's builders put the cells `0` and `1` before the test's).
fn file() -> Vec<u8> {
    mxfile(&[plain_page("P", &below_cells()).replacen(ROOT_CELLS, "", 1)]).into_bytes()
}

/// What the first page of the session's drawing holds: each shape's words, in drawing order.
fn words(s: &Session) -> Vec<String> {
    let doc = s.document().expect("a drawing");
    let page = doc.first_foreground_page().expect("a page");
    page.shapes.iter().map(|shape| words_of(doc, page.id, shape.id)).collect()
}

fn dirty(s: &mut Session) -> bool {
    run(s, "file.status", json!({}))["dirty"].as_bool().expect("a flag")
}

#[test]
fn the_page_opens_with_its_shapes_and_nothing_to_save() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("odd.drawio", &file()));
    assert_eq!(words(&s), ["Alpha", "Beta", ""]);
    assert_eq!(s.document().unwrap().pages.get(0).unwrap().connects.len(), 2, "the connector is glued at both ends");
    assert!(!dirty(&mut s), "an open is no edit");
}

#[test]
fn a_save_writes_the_cell_0_and_the_layer_that_draw_io_has_and_a_second_save_of_it_writes_the_same_bytes() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("odd.drawio", &file()));
    let first = dir.path("first.drawio");
    run(&mut s, "file.save_as", json!({ "path": first }));
    let written = std::fs::read_to_string(&first).unwrap();
    assert!(written.contains("<root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/><mxCell id=\"s1\""), "{written}");
    assert!(written.contains("value=\"Alpha\""), "{written}");
    let ids: Vec<&str> = written.split(" id=\"s").skip(1).map(|rest| rest.split('"').next().unwrap()).collect();
    assert_eq!(ids, ["1", "2", "3"], "each shape keeps its number: {written}");
    let mut again = opened(&first);
    assert_eq!(words(&again), ["Alpha", "Beta", ""]);
    assert!(!dirty(&mut again));
    let second = dir.path("second.drawio");
    run(&mut again, "file.save_as", json!({ "path": second }));
    assert_eq!(std::fs::read(&second).unwrap(), std::fs::read(&first).unwrap(), "the bytes stay when nothing was changed");
    run(&mut again, "file.save", json!({}));
    assert_eq!(std::fs::read(&second).unwrap(), std::fs::read(&first).unwrap());
}

#[test]
fn a_save_in_every_other_type_holds_the_shapes() {
    let dir = Dir::new();
    for name in ["out.vsdx", "out.odg", "out.diacraft", "out.drawio.svg", "out.drawio.png"] {
        let mut s = opened(&dir.write("odd.drawio", &file()));
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let reopened = opened(&path);
        assert_eq!(words(&reopened), ["Alpha", "Beta", ""], "{name}");
    }
}

#[test]
fn a_pasted_fragment_without_the_cell_0_pastes_its_shapes() {
    let xml = format!("<mxGraphModel><root>{}</root></mxGraphModel>", below_cells());
    let made = codec(&xml);
    assert_eq!(made.first_foreground_page().unwrap().shapes.len(), 3, "the codec makes the three shapes");
    let mut s = blank_session();
    let ids = paste(&mut s, &shapes_of(Kind::Text, xml.as_bytes()), json!({"page": 1, "x": 4.0, "y": 3.0}));
    assert_eq!(ids.len(), 3);
}
