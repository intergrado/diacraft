//! Whether a page grows by itself is said by the page that a reader of another format gives, and by the one `page.add` makes (and its table): 2, off, so that
//! another program keeps the size of such a page as DiaCraft does. A file that draws nothing opens as a new drawing, whose page says what a new drawing's says.

use diacraft_doc::{CellAddr, Document, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::legacyxmlfile::legacy_xml_open::document as legacy_drawing;
use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};

const CELL: &str = "DrawingResizeType";

/// A file that draws something, for each format whose reader makes its page from DiaCraft's start page, and the two that draw nothing and keep it.
const START_PAGE: [(&str, &str); 9] = [
    ("one.bpmn", r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="d"><process id="p"><task id="t"/></process></definitions>"#),
    (
        "one.xpdl",
        r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" Id="k" Name="K"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p" Name="P"><Activities><Activity Id="t" Name="Check"><Implementation><Task/></Implementation></Activity></Activities></WorkflowProcess></WorkflowProcesses></Package>"#,
    ),
    ("one.dot", "digraph { a -> b }"),
    ("one.mmd", "flowchart LR\nA --> B\n"),
    ("one.graphml", r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph edgedefault="directed"><node id="a"/></graph></graphml>"#),
    ("one.excalidraw", r#"{"type":"excalidraw","version":2,"elements":[{"id":"a","type":"rectangle","x":0,"y":0,"width":96,"height":48}]}"#),
    (
        "one.drawio",
        r#"<mxfile><diagram id="d"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="A" vertex="1" parent="1"><mxGeometry x="10" y="10" width="80" height="40" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#,
    ),
    ("empty.excalidraw", r#"{"type":"excalidraw","version":2,"elements":[]}"#),
    (
        "empty.drawio",
        r#"<mxfile><diagram id="d"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/></root></mxGraphModel></diagram></mxfile>"#,
    ),
];

/// The files of graphs that hold nothing, which open as a new drawing.
const NEW_DRAWING: [(&str, &str); 5] = [
    ("empty.bpmn", r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="d"/>"#),
    (
        "empty.xpdl",
        r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" Id="k" Name="K"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader></Package>"#,
    ),
    ("empty.dot", "digraph { }"),
    ("empty.mmd", "flowchart LR\n"),
    ("empty.graphml", r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph edgedefault="directed"/></graphml>"#),
];

fn opened(dir: &Dir, name: &str, text: &str) -> Session {
    let path = dir.write(name, text.as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// What each page of the document says of the cell, with its unit.
fn said(d: &Document) -> Vec<(Option<&str>, Option<&str>)> {
    d.pages
        .iter()
        .map(|page| page.sheet.cell(CELL))
        .map(|cell| (cell.and_then(|c| c.value.as_ref()).map(Value::text), cell.and_then(|c| c.unit.as_deref())))
        .collect()
}

fn of(s: &Session) -> &Document {
    s.document().unwrap()
}

#[test]
fn every_format_opens_with_a_page_that_says_it_does_not_grow() {
    let dir = Dir::new();
    for (name, text) in START_PAGE {
        let mut s = opened(&dir, name, text);
        // A page of a `.drawio` file grows as draw.io's does; these give no size in full, so they say 1.
        let want = if name.ends_with(".drawio") { "1" } else { "2" };
        assert_eq!(said(of(&s)), [(Some(want), None)], "{name}");
        assert!(!s.is_dirty() && snapshot(&s).undo_steps == 0, "{name}: opening changes nothing");
        // The file another program gets holds the cell, and a save of it with no change keeps it.
        let path = dir.path(&format!("{name}.vsdx"));
        let saved = run(&mut s, "file.save_as", json!({ "path": path }));
        assert_eq!(saved["checked"]["classes"], json!([]), "{name}: {saved}");
        let held = diacraft_vsdx::read(&std::fs::read(&path).unwrap(), &diacraft_vsdx::Limits::default()).unwrap().0;
        assert_eq!(said(&held), [(Some(want), None)], "{name}: the file");
    }
}

#[test]
fn a_file_that_draws_nothing_opens_with_the_page_of_a_new_drawing() {
    let dir = Dir::new();
    let mut new = Session::isolated();
    run(&mut new, "file.new", json!({}));
    for (name, text) in NEW_DRAWING {
        assert_eq!(said(of(&opened(&dir, name, text))), said(of(&new)), "{name}");
    }
}

#[test]
fn a_page_added_with_no_page_to_be_like_says_it_does_not_grow_and_a_new_drawing_is_as_it_was() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    assert_eq!(said(of(&s)), [(Some("1"), None)], "a new drawing's page is its template's");
    run(&mut s, "page.add", json!({}));
    assert_eq!(said(of(&s)), [(Some("1"), None), (Some("2"), None)]);
}

/// The legacy XML format states the whole page sheet: a page that does not say the cell stays without it.
#[test]
fn a_page_of_a_legacy_xml_drawing_without_the_cell_stays_without_it() {
    let dir = Dir::new();
    let page = "<Pages><Page ID='1' NameU='P' Name='P'><PageSheet><PageProps><PageWidth>10</PageWidth><PageHeight>7</PageHeight></PageProps></PageSheet></Page></Pages>";
    let s = opened(&dir, "a.vdx", &legacy_drawing(page));
    assert_eq!(said(of(&s)), [(None, None)]);
}

/// A format that cannot hold the cell, or a paper, tells nothing new of a page that had none: the file that is written reads back with both, which say what the page did without them.
#[test]
fn a_save_that_cannot_hold_the_cells_of_a_page_with_none_says_nothing_new() {
    let dir = Dir::new();
    // (A flat `.fodg` is written by Save alone, of a drawing opened from one: `odg_page_paper`.)
    for extension in ["drawio", "odg"] {
        let mut s = blank_session();
        s.edit("Test edit", |d| {
            let page = d.pages.get(0).map(|page| page.id).unwrap();
            d.counted_mut(&SheetRef::Page(page)).unwrap().remove_cell(&CellAddr::direct(CELL));
            Ok(())
        })
        .unwrap();
        let path = dir.path(&format!("none.{extension}"));
        let saved = run(&mut s, "file.save_as", json!({ "path": path }));
        // (A save as `.drawio` is not read back and compared.)
        assert!(saved["checked"].is_null() || saved["checked"]["classes"] == json!([]), "{extension}: {saved}");
        assert_eq!(saved["warnings"], json!([]), "{extension}: {saved}");
    }
}
