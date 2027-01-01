use diacraft_doc::{CellName, Sheet, Value};
use serde_json::json;

use super::*;
use crate::Session;

const MANY: u32 = 100_000;

/// A session whose page, upright Letter with Auto Size on, holds `n` small shapes on its one sheet, none with a master or a formula.
fn page_of(n: u32) -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s.execute("page.orientation", &json!({"orientation": "portrait"})).unwrap();
    s.edit("test: a full page", |doc| {
        let page = crate::draw::page_mut(doc, 1).unwrap();
        for i in 0..n {
            let mut sheet = Sheet::default();
            let (x, y) = (f64::from(i % 100) * 0.05 + 1.0, f64::from(i / 100) * 0.005 + 1.0);
            for (name, value) in [("PinX", x), ("PinY", y), ("Width", 0.04), ("Height", 0.004), ("LocPinX", 0.02), ("LocPinY", 0.002)] {
                sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value.to_string())).with_unit("IN"));
            }
            let mut shape = Shape::new(i + 1);
            shape.sheet = Arc::new(sheet);
            page.shapes.push(Arc::new(shape));
        }
        Ok(())
    })
    .unwrap();
    s.execute("page.auto_size", &json!({"on": true})).unwrap();
    s
}

fn width(s: &Session) -> f64 {
    let doc = s.document().unwrap();
    geometry(doc, &Reader::new(doc), 1).unwrap().width
}

/// Runs a command that must succeed. → how many shapes the index of the page read for it.
fn reads_of(s: &mut Session, command: &str, params: &serde_json::Value) -> usize {
    crate::tally::draw::reset();
    s.execute(command, params).unwrap();
    crate::tally::draw::shapes_read()
}

#[test]
fn each_move_on_a_page_of_a_hundred_thousand_shapes_reads_the_chunks_it_replaced_and_no_others() {
    // Counted, not timed. The first look at the page reads each shape once, at the move that takes a shape off the first sheet; each look after it reads the chunk of the shape that moved.
    let mut s = page_of(MANY);
    let one_sheet = width(&s);
    let dropped = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 8.0})).unwrap()["id"].clone();
    let mut by = |dx: f64| {
        let read = reads_of(&mut s, "shape.move", &json!({"ids": [dropped], "dx": dx, "dy": 0.0}));
        (read, width(&s) > one_sheet + 1.0)
    };
    let (first, wide) = by(8.0);
    assert!(wide, "out to a second sheet, and the others hold the first");
    assert!(first >= MANY as usize && first <= MANY as usize + 4 * CHUNK, "each shape once for the first look: {first}");
    for round in 0..5 {
        let (within, wide) = by(0.1);
        assert!(wide, "round {round}: a move on the second sheet");
        let (back, wide) = by(-8.1);
        assert!(!wide, "round {round}: and back, the sheet goes");
        let (out, wide) = by(8.0);
        assert!(wide, "round {round}");
        for read in [within, back, out] {
            assert!(read <= 4 * CHUNK, "round {round}: {read} shapes read for a move");
        }
    }
}

#[test]
fn a_page_that_nothing_left_or_that_is_one_sheet_is_not_looked_at() {
    let mut s = page_of(200);
    let before = s.document().unwrap().clone();
    assert!(Look::of(&before, 1).unwrap().trimmed(Span::default()).is_none(), "one sheet has none to lose");
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 12.0, "y": 8.0})).unwrap();
    let wide = s.document().unwrap().clone();
    let look = Look::of(&wide, 1).unwrap();
    assert!(!look.lost(&wide, &wide, &Grown::default()), "nothing changed");
    s.execute("shape.move", &json!({"ids": [1, 201], "dx": 0.2, "dy": 0.2})).unwrap();
    let moved = s.document().unwrap().clone();
    assert!(!Look::of(&moved, 1).unwrap().lost(&moved, &wide, &Grown::default()), "each shape is on the sheets it was on");
    // What a command that sets the size of the page leaves off a sheet did not leave it.
    assert!(!look.lost(&wide, &before, &Grown::default()), "the page is not the size it was, and nothing says that Auto Size did that");
    let mut typed = moved.clone();
    assert!(!shrink_pages(&mut typed, &wide, &Grown::default()), "an edit that only typed asks no page");
    assert_eq!(typed, moved);
}
