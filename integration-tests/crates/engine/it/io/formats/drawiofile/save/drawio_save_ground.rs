//! The ground of the words of an HTML label is kept by a save (S-R62): a file is opened and saved as draw.io, and draw.io shows the same ground, for a
//! shape and for a connector. A connector without a label has a ground in the drawing, which covers the line when words are typed on it, and a save writes no color for it.

use diacraft_doc::{Document, Owner, Resolver, SheetRef};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_labels::{connector, doc_of, file_on, open, vtx};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save, style_of};
use crate::run;

const DARK: &str = "#1F2937";

fn file(cell: &str) -> String {
    format!(
        "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cell}</root></mxGraphModel></diagram></mxfile>"
    )
}

fn words() -> String {
    "&lt;span style=&quot;background-color:#1f2937;color:#ffffff&quot;&gt;light words&lt;/span&gt;".to_owned()
}

/// A shape and a connector, each with `value` as its label.
fn cells(value: &str) -> [String; 2] {
    let shape = format!(
        "<mxCell id=\"2\" value=\"{value}\" style=\"html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"40\" y=\"40\" width=\"200\" height=\"100\" as=\"geometry\"/></mxCell>"
    );
    let line = format!(
        "<mxCell id=\"2\" value=\"{value}\" style=\"html=1;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"300\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"300\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    );
    [shape, line]
}

/// A file with two boxes and one connector between them: `value` is its label when given, and `style` its style.
fn line_file(style: &str, value: Option<&str>) -> Vec<u8> {
    let value = value.map_or_else(String::new, |value| format!(" value=\"{value}\""));
    let style = format!("exitX=1;exitY=0.5;entryX=0;entryY=0.5;{style}");
    let line = format!(
        "<mxCell id=\"e\"{value} style=\"{style}\" edge=\"1\" parent=\"1\" source=\"p\" target=\"q\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
    );
    let cells = format!("{}{}{line}", vtx("p", "1", 100.0, 100.0), vtx("q", "1", 500.0, 100.0));
    file_on(&cells)
}

/// The value of the cell `name` of shape `id` as its text, empty when it has none.
fn text_at(doc: &Document, id: u32, name: &str) -> String {
    let at = doc.find_shape(Owner::Page(1), id).expect("the shape");
    let addr = diacraft_doc::CellAddr::direct(name);
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr).and_then(|found| found.value.cell.and_then(|cell| cell.value.clone()));
    found.map(|value| value.text().to_owned()).unwrap_or_default()
}

/// A shape of the first page that is not a connector.
fn box_id(doc: &Document) -> u32 {
    doc.pages.get(0).expect("a page").shapes.iter().find(|shape| shape.sheet.cell("BeginX").is_none()).expect("a box").id
}

#[test]
fn the_ground_of_a_shapes_and_of_a_connectors_words_is_said_again_by_a_save() {
    // A label with a comment in its markup is never kept, so a save writes it anew and says the ground in the style.
    for cell in cells(&format!("{}&lt;!----&gt;", words())) {
        let (xml, _) = save(&reopen(&file(&cell)));
        assert_eq!(key_of(&xml, "s1", "labelBackgroundColor").as_deref(), Some(DARK), "{xml}");
        let (again, _) = save(&reopen(&xml));
        assert_eq!(key_of(&again, "s1", "labelBackgroundColor").as_deref(), Some(DARK), "{again}");
    }
}

#[test]
fn a_label_nobody_changed_brings_its_own_ground_and_the_style_says_none() {
    for cell in cells(&words()) {
        let (xml, _) = save(&reopen(&file(&cell)));
        assert!(xml.contains(&format!("value=\"{}\"", words())), "{xml}");
        assert_eq!(key_of(&xml, "s1", "labelBackgroundColor"), None, "{xml}");
    }
}

#[test]
fn words_typed_on_a_connector_without_a_label_stand_on_its_ground() {
    for (style, ground) in [("", "#FFFFFF"), ("labelBackgroundColor=#FFE6CC;", "#FFE6CC"), ("labelBackgroundColor=none;", "0")] {
        for value in [None, Some("Yes")] {
            let (mut session, _dir) = open(&line_file(style, value));
            let id = connector(doc_of(&session)).id;
            assert_eq!(text_at(doc_of(&session), id, "TextBkgnd"), ground, "{style} {value:?} before typing");
            run(&mut session, "shape.set_text", json!({"page": 1, "id": id, "text": "words"}));
            assert_eq!(text_at(doc_of(&session), id, "TextBkgnd"), ground, "{style} {value:?} after typing");
        }
    }
}

#[test]
fn a_drawio_file_with_a_connector_without_a_label_keeps_its_bytes_and_style() {
    let (mut session, _dir) = open(&line_file("edgeStyle=orthogonalEdgeStyle;rounded=0;", None));
    let id = connector(doc_of(&session)).id;
    let name = format!("s{id}");
    let (first, _) = save(doc_of(&session));
    let (second, _) = save(&reopen(&first));
    assert_eq!(second, first, "a save with no change keeps its bytes");
    let was = style_of(&first, &name);
    let moved = box_id(doc_of(&session));
    run(&mut session, "shape.move", json!({"page": 1, "ids": [moved], "dx": 1.0, "dy": -0.5}));
    let (after, _) = save(doc_of(&session));
    assert_eq!(style_of(&after, &name), was, "the connector's style is as it was");
    assert_eq!(key_of(&after, &name, "labelBackgroundColor").as_deref(), Some("none"), "a connector with no words writes no color for its ground");
}
