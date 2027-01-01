//! **A page of a `.drawio` file grows by its own format**: the sheet of Auto Size is the page format of the file, edge to edge,
//! and a format that no paper is says `DrawingResizeType` 2 to another program and keeps Auto Size on here by a row of the page.

use diacraft_doc::{SectionKey, Value};
use diacraft_engine::Session;
use diacraft_testkit::mxfile::mxfile;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::doc;
use crate::io::formats::drawiofile::drawio_print_setup::{page_of, paper};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The boxes of V191: `a` at (100, 400) px and `b` at (200, 200) px, each 120 by 60 px.
fn boxes() -> String {
    [("a", 100.0, 400.0), ("b", 200.0, 200.0)]
        .iter()
        .map(|(id, x, y)| {
            format!("<mxCell id=\"{id}\" value=\"{id}\" style=\"rounded=0;html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"120\" height=\"60\" as=\"geometry\"/></mxCell>")
        })
        .collect()
}

fn file(size: (&str, &str), scale: f64) -> Vec<u8> {
    mxfile(&[page_of(&paper(size, scale), &boxes())]).into_bytes()
}

fn open(dir: &Dir, name: &str, bytes: &[u8]) -> Session {
    opened(&dir.write(name, bytes))
}

fn cell(s: &Session, name: &str) -> Option<f64> {
    doc(s).pages.get(0).and_then(|page| page.sheet.cell(name)).and_then(|cell| cell.value.as_ref()?.number())
}

fn row(s: &Session, name: &str) -> Option<String> {
    let rows = &doc(s).pages.get(0)?.sheet.section(&SectionKey::new("User", None))?.rows;
    let row = rows.iter().find(|row| row.name.as_deref() == Some(name))?;
    row.cells.get("Value").and_then(|cell| cell.value.as_ref()).map(Value::text).map(str::to_owned)
}

fn size(s: &Session) -> (f64, f64) {
    (cell(s, "PageWidth").unwrap(), cell(s, "PageHeight").unwrap())
}

fn close(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).abs() < 1e-3 && (got.1 - want.1).abs() < 1e-3, "{what}: {got:?}, want {want:?}");
}

/// The IDs of the boxes `a` and `b`.
fn ids(s: &Session) -> (u32, u32) {
    let shapes = &doc(s).pages.get(0).unwrap().shapes;
    let ids: Vec<u32> = shapes.iter().map(|shape| shape.id).collect();
    (ids[0], ids[1])
}

fn pin_x(s: &Session, id: u32) -> f64 {
    let shape = doc(s).pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    shape.sheet.cell("PinX").and_then(|cell| cell.value.as_ref()?.number()).unwrap()
}

fn move_box(s: &mut Session, id: u32, dx: f64) {
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": 0.0}));
}

fn auto_size(s: &mut Session) -> Json {
    run(s, "page.setup", json!({"page": 1}))["auto_size"].clone()
}

/// The text of the file that `s` is saved to as `name`.
fn saved(dir: &Dir, s: &mut Session, name: &str) -> String {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    String::from_utf8(dir.read(name)).unwrap()
}

#[test]
fn a_format_that_is_no_paper_grows_by_its_own_sheets_and_one_undo_takes_them_back() {
    let dir = Dir::new();
    let mut s = open(&dir, "v.drawio", &file(("1600", "1200"), 1.0));
    close(size(&s), (16.0, 12.0), "opened");
    assert_eq!(["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"].map(|name| cell(&s, name)), [Some(0.0); 4]);
    assert_eq!((cell(&s, "PaperKind"), cell(&s, "PrintPageOrientation"), cell(&s, "DrawingResizeType")), (None, Some(2.0), Some(2.0)));
    assert_eq!((row(&s, "drawio_paper"), row(&s, "drawio_auto_size")), (Some("1600 1200".to_owned()), Some("1".to_owned())));
    assert_eq!(auto_size(&mut s), json!(true));
    let (_, b) = ids(&s);
    let start = pin_x(&s, b);
    move_box(&mut s, b, 15.0);
    close(size(&s), (32.0, 12.0), "b past the edge");
    close((pin_x(&s, b), 0.0), (start + 15.0, 0.0), "no box carried");
    assert_eq!(cell(&s, "PaperKind"), None, "a format has no paper to name");
    let xml = saved(&dir, &mut s, "grown.drawio");
    assert!(xml.contains("pageWidth=\"1600\"") && xml.contains("pageHeight=\"1200\"") && xml.contains("x=\"1700\""), "{xml}");
    close(size(&open(&dir, "again.drawio", xml.as_bytes())), (32.0, 12.0), "opened again");
    run(&mut s, "edit.undo", json!({}));
    close(size(&s), (16.0, 12.0), "one step");
    run(&mut s, "edit.redo", json!({}));
    move_box(&mut s, b, -15.0);
    close(size(&s), (16.0, 12.0), "b back");
}

#[test]
fn the_sheets_at_the_left_go_when_nothing_holds_them() {
    let dir = Dir::new();
    let mut s = open(&dir, "v.drawio", &file(("1600", "1200"), 1.0));
    let (a, b) = ids(&s);
    let start = pin_x(&s, b);
    run(&mut s, "shape.delete", json!({"ids": [a]}));
    move_box(&mut s, b, 15.0);
    close(size(&s), (16.0, 12.0), "one sheet");
    close((pin_x(&s, b), 0.0), (start - 1.0, 0.0), "b carried 16 in to the left");
}

#[test]
fn auto_size_of_a_format_goes_through_a_vsdx_file_and_turned_off_takes_the_row_away() {
    let dir = Dir::new();
    let mut s = open(&dir, "v.drawio", &file(("1600", "1200"), 1.0));
    run(&mut s, "file.save_as", json!({ "path": dir.path("v.vsdx") }));
    let mut s = open(&dir, "v.vsdx", &dir.read("v.vsdx"));
    assert_eq!(auto_size(&mut s), json!(true));
    let (_, b) = ids(&s);
    move_box(&mut s, b, 15.0);
    close(size(&s), (32.0, 12.0), "grows");
    move_box(&mut s, b, -15.0);
    run(&mut s, "page.auto_size", json!({"on": false}));
    assert_eq!((row(&s, "drawio_auto_size"), cell(&s, "DrawingResizeType")), (None, Some(2.0)));
    assert_eq!(auto_size(&mut s), json!(false));
    move_box(&mut s, b, 15.0);
    close(size(&s), (16.0, 12.0), "off");
    move_box(&mut s, b, -15.0);
    run(&mut s, "page.auto_size", json!({"on": true}));
    assert_eq!((row(&s, "drawio_auto_size"), cell(&s, "DrawingResizeType")), (Some("1".to_owned()), Some(2.0)));
    assert_eq!(auto_size(&mut s), json!(true));
}

/// A page of a file's format that was given a named size has Auto Size turned off and on as any other page has. Catches the row of the format that keeps it on.
#[test]
fn auto_size_is_turned_off_on_a_page_of_a_format_that_was_given_a_named_size() {
    let dir = Dir::new();
    let mut s = open(&dir, "v.drawio", &file(("1600", "1200"), 1.0));
    run(&mut s, "page.size", json!({"page": 1, "preset": "letter"}));
    assert_eq!(auto_size(&mut s), json!(true), "a page of whole sheets goes on growing");
    let was = size(&s);
    run(&mut s, "page.auto_size", json!({"on": false}));
    assert_eq!(auto_size(&mut s), json!(false));
    let (_, b) = ids(&s);
    move_box(&mut s, b, 15.0);
    close(size(&s), was, "off");
    move_box(&mut s, b, -15.0);
    for on in [true, false] {
        run(&mut s, "page.auto_size", json!({ "on": on }));
        assert_eq!(auto_size(&mut s), json!(on));
    }
}

#[test]
fn a_print_scale_makes_the_sheets_of_a_format_larger() {
    let dir = Dir::new();
    let mut s = open(&dir, "v.drawio", &file(("1600", "1200"), 2.0));
    close(size(&s), (32.0, 24.0), "opened");
    let (_, b) = ids(&s);
    move_box(&mut s, b, 31.0);
    close(size(&s), (64.0, 24.0), "b past the edge");
}

#[test]
fn a_format_that_is_a_paper_grows_by_it_and_keeps_the_format_of_the_file() {
    let dir = Dir::new();
    let mut s = open(&dir, "a4.drawio", &file(("827", "1169"), 1.0));
    assert_eq!((cell(&s, "PaperKind"), cell(&s, "PrintPageOrientation"), cell(&s, "DrawingResizeType")), (Some(9.0), Some(1.0), Some(1.0)));
    assert_eq!((row(&s, "drawio_paper"), row(&s, "drawio_auto_size")), (Some("827 1169".to_owned()), None));
    let (_, b) = ids(&s);
    move_box(&mut s, b, 7.5);
    close(size(&s), (16.54, 11.69), "b past the edge");
    let xml = saved(&dir, &mut s, "grown.drawio");
    assert!(xml.contains("pageWidth=\"827\"") && xml.contains("x=\"950\""), "{xml}");
    let mut again = open(&dir, "again.drawio", xml.as_bytes());
    assert_eq!(saved(&dir, &mut again, "same.drawio"), xml, "no change, the same bytes");
    let (a, _) = ids(&again);
    run(&mut again, "sheet.set_cell", json!({"page": 1, "id": a, "cell": "FillForegnd", "formula": "RGB(255,0,0)"}));
    assert!(saved(&dir, &mut again, "filled.drawio").contains("pageWidth=\"827\""));
}
