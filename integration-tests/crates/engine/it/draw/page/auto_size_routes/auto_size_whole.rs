//! **The first edit makes whole sheets**: a page with Auto Size on whose size is no count of whole sheets becomes one at the first edit that puts,
//! moves, sizes or takes away a shape, holding its paper upright where it says no way, and the edit writes the paper and the way. A size that a person sets turns Auto Size off.

use diacraft_doc::Value;
use diacraft_engine::Session;
use diacraft_testkit::build::package::{PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{run, snapshot};

const A4: &str = "9";
const A4_SHORT: f64 = 210.0 / 25.4;
const A4_LONG: f64 = 297.0 / 25.4;

const SIDEWAYS: &str = r#"<Cell N="PrintPageOrientation" V="2"/>"#;

/// A size or a place, in inches.
type Pair = (f64, f64);

/// A box of 1.2 by 0.8 in whose pin is at (`x`, `y`).
fn boxed(id: u32, (x, y): (f64, f64)) -> String {
    let cells = [("PinX", x), ("PinY", y), ("Width", 1.2), ("Height", 0.8), ("LocPinX", 0.6), ("LocPinY", 0.4)];
    shape(id, &cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect::<String>())
}

/// A file of one page `width` by `height` in on the paper `kind`, with margins of 0.25 in, the page's other cells `more`, and a box at each of `pins` (IDs from 1), opened. → the session.
fn opened(dir: &Dir, (width, height): (f64, f64), kind: &str, more: &str, pins: &[(f64, f64)]) -> Session {
    let margins: String = ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"]
        .iter()
        .map(|name| format!(r#"<Cell N="{name}" V="0.25"/>"#))
        .collect();
    let paper = if kind.is_empty() { String::new() } else { format!(r#"<Cell N="PaperKind" V="{kind}"/>"#) };
    let sheet = format!(r#"<Cell N="PageWidth" V="{width}"/><Cell N="PageHeight" V="{height}"/>{margins}{paper}{more}"#);
    let boxes: String = pins.iter().zip(1..).map(|(pin, id)| boxed(id, *pin)).collect();
    let page = PageSpec::new(1, "Page-1").sheet(&sheet).shapes(&boxes);
    let path = dir.write("whole.vsdx", &VsdxBuilder::new().page(page).build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    assert!(!s.is_dirty() && snapshot(&s).undo_steps == 0, "opening changes nothing");
    s
}

fn page_cell<'s>(s: &'s Session, name: &str) -> Option<&'s str> {
    doc(s).pages.get(0).and_then(|page| page.sheet.cell(name)).and_then(|cell| cell.value.as_ref()).map(Value::text)
}

fn number(s: &Session, name: &str) -> f64 {
    page_cell(s, name).unwrap_or_else(|| panic!("no {name}")).parse().unwrap()
}

fn size(s: &Session) -> (f64, f64) {
    (number(s, "PageWidth"), number(s, "PageHeight"))
}

fn pin(s: &Session, id: u32) -> (f64, f64) {
    let shape = doc(s).pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    let at = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap();
    (at("PinX"), at("PinY"))
}

fn close(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).abs() < 1e-3 && (got.1 - want.1).abs() < 1e-3, "{what}: {got:?}, want {want:?}");
}

fn move_box(s: &mut Session, id: u32, dx: f64) {
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": 0.0}));
}

/// (a) to (e): a box moved 0.2 in (3 in to the left in (e)) on pages that are no count of whole sheets.
#[test]
fn the_first_move_makes_whole_upright_sheets_and_one_undo_gives_the_page_back() {
    let dir = Dir::new();
    let upright = (A4_SHORT, A4_LONG);
    let sideways = (A4_LONG, A4_SHORT);
    let cases: [(&str, Pair, Pair, &str, f64, Pair, Pair); 8] = [
        ("a", (4.1, 1.8), (2.05, 0.9), "", 0.2, upright, (2.25, 0.9)),
        ("a, sideways", (4.1, 1.8), (2.05, 0.9), SIDEWAYS, 0.2, sideways, (2.25, 0.9)),
        ("b", (40.0, 30.0), (20.0, 15.0), "", 0.2, upright, (4.6646, 3.8071)),
        ("b, sideways", (40.0, 30.0), (20.0, 15.0), SIDEWAYS, 0.2, sideways, (9.0071, 7.2323)),
        ("c", (A4_LONG, A4_SHORT), (5.85, 4.13), "", 0.2, upright, (6.05, 4.13)),
        ("c, sideways", (A4_LONG, A4_SHORT), (5.85, 4.13), SIDEWAYS, 0.2, sideways, (6.05, 4.13)),
        ("d", (14.6, 6.1), (7.0, 3.0), "", 0.2, upright, (7.2, 3.0)),
        ("e", (4.1, 1.8), (2.05, 0.9), "", -3.0, upright, (6.8177, 0.9)),
    ];
    for (what, page, start, more, dx, want_size, want_pin) in cases {
        let mut s = opened(&dir, page, A4, more, &[start]);
        move_box(&mut s, 1, dx);
        close(size(&s), want_size, what);
        close(pin(&s, 1), want_pin, what);
        assert_eq!(page_cell(&s, "PrintPageOrientation"), Some(if more.is_empty() { "1" } else { "2" }), "{what}");
        run(&mut s, "edit.undo", json!({}));
        close(size(&s), page, what);
        close(pin(&s, 1), start, what);
        assert_eq!(page_cell(&s, "PrintPageOrientation"), (!more.is_empty()).then_some("2"), "{what}: undone");
    }
}

/// (d) with a second box, and (f): a page that holds shapes on two sheets keeps both.
#[test]
fn a_page_that_holds_shapes_on_two_sheets_keeps_both() {
    let dir = Dir::new();
    let mut s = opened(&dir, (14.6, 6.1), A4, "", &[(7.0, 3.0), (13.0, 3.0)]);
    move_box(&mut s, 1, 0.2);
    close(size(&s), (A4_SHORT * 2.0 - 0.5, A4_LONG), "d with two boxes");
    close(pin(&s, 2), (13.0, 3.0), "no box carried");
    let letter = r#"<Cell N="PrintPageOrientation" V="1"/><Cell N="DrawingResizeType" V="1"/>"#;
    let mut s = opened(&dir, (12.0, 11.0), "1", letter, &[(11.0, 5.0)]);
    move_box(&mut s, 1, 0.2);
    close(size(&s), (8.5, 11.0), "f");
    close(pin(&s, 1), (3.2, 5.0), "f");
    let mut s = opened(&dir, (12.0, 11.0), "1", letter, &[(11.0, 5.0), (2.0, 5.0)]);
    move_box(&mut s, 1, 0.2);
    close(size(&s), (16.5, 11.0), "f with two boxes");
}

/// A drawing that stands whole to the left of the page or below it and may not be carried, as one whose pin is under `GUARD`, leaves the page one sheet. Catches a page that is given no width
/// or no height, which nothing can be put on, exported or set up any more.
#[test]
fn a_page_whose_drawing_stands_beside_it_and_may_not_be_carried_has_one_sheet() {
    let dir = Dir::new();
    let letter = r#"<Cell N="PrintPageOrientation" V="1"/><Cell N="DrawingResizeType" V="1"/>"#;
    let cases: [(Pair, Pair, &str, &str); 2] =
        [((8.0, 11.0), (-7.0, 5.0), "PinX", "GUARD(-7 in)"), ((8.5, 10.0), (4.0, -9.0), "PinY", "GUARD(-9 in)")];
    for (page, beside, cell, formula) in cases {
        let mut s = opened(&dir, page, "1", letter, &[beside, (4.0, 5.0)]);
        run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": cell, "formula": formula}));
        run(&mut s, "shape.delete", json!({"ids": [2]}));
        close(size(&s), (8.5, 11.0), cell);
        close(pin(&s, 1), beside, cell);
    }
}

/// A page that says nothing of its paper is given it, US Letter too, and the way it is held: another program then takes the same sheet.
#[test]
fn the_edit_writes_the_paper_and_the_way_a_page_did_not_say() {
    let dir = Dir::new();
    let mut s = opened(&dir, (4.1, 1.8), "", "", &[(2.05, 0.9)]);
    move_box(&mut s, 1, 0.2);
    close(size(&s), (8.5, 11.0), "a size of no paper is US Letter, upright");
    assert_eq!((page_cell(&s, "PaperKind"), page_cell(&s, "PrintPageOrientation")), (Some("1"), Some("1")));
}

#[test]
fn a_page_with_auto_size_off_and_an_edit_of_words_or_a_look_keep_their_size() {
    let dir = Dir::new();
    let off = r#"<Cell N="DrawingResizeType" V="2"/>"#;
    let mut s = opened(&dir, (4.1, 1.8), A4, off, &[(2.05, 0.9)]);
    move_box(&mut s, 1, 0.2);
    close(size(&s), (4.1, 1.8), "off");
    let mut s = opened(&dir, (4.1, 1.8), A4, "", &[(2.05, 0.9)]);
    run(&mut s, "shape.set_text", json!({"id": 1, "text": "words"}));
    close(size(&s), (4.1, 1.8), "a text");
}

/// A size given to the page on purpose that is no count of whole sheets turns Auto Size off in the same step, so that the next move keeps it.
#[test]
fn a_size_set_on_purpose_stays_and_turns_auto_size_off() {
    let dir = Dir::new();
    let mut s = opened(&dir, (A4_SHORT, A4_LONG), A4, "", &[(4.0, 5.0)]);
    run(&mut s, "page.size", json!({"width": 40.0, "height": 30.0}));
    assert_eq!(page_cell(&s, "DrawingResizeType"), Some("2"));
    move_box(&mut s, 1, 0.2);
    close(size(&s), (40.0, 30.0), "kept");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(page_cell(&s, "DrawingResizeType"), None, "one step with the size");
    close(size(&s), (A4_SHORT, A4_LONG), "undone");
}
