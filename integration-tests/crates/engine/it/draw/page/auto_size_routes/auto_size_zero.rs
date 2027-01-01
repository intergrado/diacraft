//! **The rulers' zero stays with the drawing**: where Auto Size carries the drawing, each ruler's origin moves by as much, the grid's with it where
//! the two were one, in the same undo step.

use diacraft_doc::Value;
use diacraft_engine::Session;
use diacraft_testkit::build::package::{PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::Dir;

/// A box of 1.2 by 0.8 in whose pin is at (`x`, `y`).
fn boxed(id: u32, (x, y): (f64, f64)) -> String {
    let cells = [("PinX", x), ("PinY", y), ("Width", 1.2), ("Height", 0.8), ("LocPinX", 0.6), ("LocPinY", 0.4)];
    shape(id, &cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect::<String>())
}

/// A file of an 8.5 by 11 in Letter page with margins of 0.25 in and Auto Size on, with the page's other cells `more`, box A (`ID` 1) at (4, 5) and box B (`ID` 2) at (3, 3), opened.
fn opened(dir: &Dir, more: &str) -> Session {
    let margins: String = ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"]
        .iter()
        .map(|name| format!(r#"<Cell N="{name}" V="0.25"/>"#))
        .collect();
    let said = r#"<Cell N="PaperKind" V="1"/><Cell N="PrintPageOrientation" V="1"/><Cell N="DrawingResizeType" V="1"/>"#;
    let sheet = format!(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>{margins}{said}{more}"#);
    let page = PageSpec::new(1, "Page-1").sheet(&sheet).shapes(&format!("{}{}", boxed(1, (4.0, 5.0)), boxed(2, (3.0, 3.0))));
    let path = dir.write("zero.vsdx", &VsdxBuilder::new().page(page).build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The number the page holds in the cell `name`, 0 when it holds none.
fn number(s: &Session, name: &str) -> f64 {
    let cell = doc(s).pages.get(0).and_then(|page| page.sheet.cell(name)).and_then(|cell| cell.value.as_ref());
    cell.map(Value::text).map_or(0.0, |text| text.parse().unwrap())
}

fn pin_x(s: &Session, id: u32) -> f64 {
    let shape = doc(s).pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    shape.sheet.cell("PinX").and_then(|cell| cell.value.as_ref()?.number()).unwrap()
}

/// `PageWidth`, `PageHeight`, `XRulerOrigin`, `XGridOrigin`, `YRulerOrigin`, `YGridOrigin`.
fn page(s: &Session) -> [f64; 6] {
    ["PageWidth", "PageHeight", "XRulerOrigin", "XGridOrigin", "YRulerOrigin", "YGridOrigin"].map(|name| number(s, name))
}

fn close(got: &[f64], want: &[f64], what: &str) {
    assert!(got.iter().zip(want).all(|(got, want)| (got - want).abs() < 1e-6), "{what}: {got:?}, want {want:?}");
}

fn move_b(s: &mut Session, dx: f64, dy: f64) {
    run(s, "shape.move", json!({"ids": [2], "dx": dx, "dy": dy}));
}

#[test]
fn a_sheet_at_the_left_moves_the_zero_of_the_ruler_and_of_the_grid_and_takes_it_back() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    move_b(&mut s, -4.0, 0.0);
    close(&page(&s), &[16.5, 11.0, 8.0, 8.0, 0.0, 0.0], "out to the left");
    close(&[pin_x(&s, 1)], &[12.0], "A is carried");
    run(&mut s, "edit.undo", json!({}));
    close(&page(&s), &[8.5, 11.0, 0.0, 0.0, 0.0, 0.0], "one step");
    run(&mut s, "edit.redo", json!({}));
    move_b(&mut s, 8.0, 0.0);
    close(&page(&s), &[8.5, 11.0, 0.0, 0.0, 0.0, 0.0], "back on to A's sheet");
}

#[test]
fn a_grid_origin_that_was_not_at_the_zero_stays_and_a_sheet_at_the_bottom_moves_both() {
    let dir = Dir::new();
    let mut s = opened(&dir, r#"<Cell N="XRulerOrigin" V="1"/><Cell N="XGridOrigin" V="0"/>"#);
    move_b(&mut s, -4.0, 0.0);
    close(&page(&s)[2..4], &[9.0, 0.0], "a zero that was moved");
    let mut s = opened(&dir, "");
    move_b(&mut s, 0.0, -4.0);
    close(&page(&s)[4..6], &[10.5, 10.5], "out to the bottom");
    close(&page(&s)[2..4], &[0.0, 0.0], "nothing across");
}
