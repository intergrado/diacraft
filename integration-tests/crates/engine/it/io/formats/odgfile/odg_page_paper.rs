//! A drawing of DiaCraft's own saved as `.odg`, and a flat drawing saved in its place: what their pages say of their paper and their growth.

use diacraft_doc::{Document, Value};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in};
use crate::{blank_session, run};

/// What the first page says of its paper, the way it is held and `DrawingResizeType`.
fn said(d: &Document) -> (Option<&str>, Option<&str>, Option<&str>) {
    let text = |name: &str| d.pages.get(0).and_then(|page| page.sheet.cell(name)).and_then(|cell| cell.value.as_ref()).map(Value::text);
    (text("PaperKind"), text("PrintPageOrientation"), text("DrawingResizeType"))
}

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The last part: a page of a new drawing that says nothing of its paper says nothing of it when the file is read again.
#[test]
fn a_new_drawing_whose_page_says_no_paper_says_none_when_read_again() {
    let dir = Dir::new();
    let mut s = blank_session();
    assert_eq!(said(doc(&s)), (None, None, Some("2")));
    let path = dir.path("blank.odg");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    assert_eq!(said(doc(&reopened(&path))), (None, None, Some("2")));
}

#[test]
fn a_page_whose_auto_size_is_on_is_read_again_with_it_on() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "page.auto_size", json!({ "on": true }));
    let path = dir.path("grows.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(said(doc(&reopened(&path))).2, Some("1"));
}

/// A flat drawing has no place for the cell: saved with the page as the reader gives it, and with its shapes moved, as before; with Auto Size on, it is refused in words.
#[test]
fn a_flat_drawing_is_saved_as_before_and_refused_with_auto_size_on() {
    let dir = Dir::new();
    let shape = r#"<draw:rect draw:name="A" svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/>"#;
    let mut s = open_bytes_in(&dir, "a.fodg", &Drawing::new().page(shape).flat_bytes());
    assert_eq!(said(doc(&s)), (Some("9"), Some("1"), Some("2")));
    let saved = run(&mut s, "file.save", json!({ "force": true }));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    let id = doc(&s).pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.5 }));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    run(&mut s, "page.auto_size", json!({ "on": true }));
    let refused = s.execute("file.save", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("a flat file (.fodg) has no place"), "{refused}");
}
