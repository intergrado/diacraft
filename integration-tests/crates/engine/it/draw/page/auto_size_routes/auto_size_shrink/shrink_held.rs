//! What holds a sheet of a page with Auto Size on, and what keeps a page as it is.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, Sheet, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::MAX_SHIFT_SHAPES;
use serde_json::json;

use super::super::{auto_size, drop_at, id_of, near, size};
use super::{delete, move_by, pin, upright};
use crate::{blank_session, check_session, run};

/// An upright page of two sheets across: a shape on the first and one on the second.
fn two_sheets() -> (Session, u32, u32) {
    let mut s = upright();
    let first = drop_at(&mut s, 4.0, 5.0);
    let second = drop_at(&mut s, 12.0, 5.0);
    assert!(near(size(&mut s).0, 16.5));
    (s, first, second)
}

fn set_cell(s: &mut Session, id: Option<u32>, name: &str, formula: &str) {
    let mut params = json!({"page": 1, "cell": name, "formula": formula});
    if let Some(id) = id {
        params["id"] = json!(id);
    }
    run(s, "sheet.set_cell", params);
}

#[test]
fn a_shape_on_a_hidden_layer_holds_its_sheet() {
    let (mut s, first, second) = two_sheets();
    let hidden = drop_at(&mut s, 12.0, 8.0);
    run(&mut s, "layer.add", json!({"name": "Notes", "page": 1, "visible": false}));
    run(&mut s, "layer.assign", json!({"ids": [hidden], "layers": ["Notes"], "page": 1}));
    move_by(&mut s, first, 0.1, 0.0);
    assert!(near(size(&mut s).0, 16.5), "a nudge of another shape leaves the page: {:?}", size(&mut s));
    delete(&mut s, &[second]);
    assert!(near(size(&mut s).0, 16.5), "the hidden shape is on the sheet: {:?}", size(&mut s));
    delete(&mut s, &[hidden]);
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));
}

#[test]
fn a_guide_and_a_shape_off_the_page_hold_no_sheet() {
    let (mut s, _, second) = two_sheets();
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 14.0}));
    // Put off the page while Auto Size is off, it stays off it, and is on none of its sheets.
    auto_size(&mut s, false);
    let off = drop_at(&mut s, 30.0, 5.0);
    auto_size(&mut s, true);
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
    delete(&mut s, &[second]);
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));
    assert!(near(pin(&s, off).0, 30.0), "{:?}", pin(&s, off));
}

#[test]
fn a_frame_that_takes_the_size_of_its_page_goes_with_the_page() {
    let mut s = upright();
    drop_at(&mut s, 4.0, 5.0);
    let frame = drop_at(&mut s, 4.0, 5.5);
    for (name, formula) in [
        ("Width", "GUARD(ThePage!PageWidth)"),
        ("Height", "GUARD(ThePage!PageHeight)"),
        ("PinX", "GUARD(ThePage!PageWidth*0.5)"),
        ("PinY", "GUARD(ThePage!PageHeight*0.5)"),
    ] {
        set_cell(&mut s, Some(frame), name, formula);
    }
    let goes = drop_at(&mut s, 12.0, 5.0);
    assert!(near(super::cell(&s, frame, "Width"), 16.5), "the frame follows the growth");
    delete(&mut s, &[goes]);
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));
    assert!(near(super::cell(&s, frame, "Width"), 8.5), "and the page's way back");
}

#[test]
fn a_page_with_auto_size_off_keeps_its_sheets() {
    let (mut s, _, second) = two_sheets();
    auto_size(&mut s, false);
    delete(&mut s, &[second]);
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
}

#[test]
fn an_edit_that_takes_nothing_from_a_sheet_leaves_the_page_and_the_next_that_does_does_not() {
    let (mut s, first, second) = two_sheets();
    // The page gets a third sheet that holds nothing, as a file or a hand gives it one: no shape left a sheet.
    set_cell(&mut s, None, "PageWidth", "24.5 in");
    assert!(near(size(&mut s).0, 24.5), "{:?}", size(&mut s));
    move_by(&mut s, first, 0.5, 0.0);
    move_by(&mut s, second, 0.5, 0.0);
    drop_at(&mut s, 4.0, 8.0);
    assert!(near(size(&mut s).0, 24.5), "moves on a sheet and a drop take nothing from one: {:?}", size(&mut s));
    delete(&mut s, &[second]);
    assert!(near(size(&mut s).0, 8.5), "both sheets that hold nothing go: {:?}", size(&mut s));
}

#[test]
fn typing_changes_no_page_size() {
    let (mut s, first, second) = two_sheets();
    // A shape as wide as its words say.
    set_cell(&mut s, Some(second), "Width", "IF(LEN(SHAPETEXT(TheText))>5,3 in,1 in)");
    set_cell(&mut s, Some(second), "PinX", "7.6 in");
    run(&mut s, "shape.set_text", json!({"id": second, "page": 1, "text": "long enough"}));
    move_by(&mut s, first, 0.1, 0.0);
    set_cell(&mut s, None, "PageWidth", "16.5 in");
    assert!(near(super::cell(&s, second, "Width"), 3.0), "the words give it its width: {}", super::cell(&s, second, "Width"));
    run(&mut s, "shape.set_text", json!({"id": second, "page": 1, "text": "no"}));
    assert!(near(super::cell(&s, second, "Width"), 1.0), "{}", super::cell(&s, second, "Width"));
    assert!(near(size(&mut s).0, 16.5), "the page waits for an edit that moves something: {:?}", size(&mut s));
}

#[test]
fn a_locked_shape_is_carried_with_the_page_and_keeps_its_sheet() {
    let mut s = upright();
    let locked = drop_at(&mut s, 4.0, 5.0);
    let left = drop_at(&mut s, -2.0, 5.0);
    set_cell(&mut s, Some(locked), "LockMoveX", "1");
    assert!(near(pin(&s, locked).0, 12.0));
    delete(&mut s, &[left]);
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));
    assert!(near(pin(&s, locked).0, 4.0), "the page's origin moves, not the shape on it: {:?}", pin(&s, locked));

    let (mut s, first, second) = two_sheets();
    set_cell(&mut s, Some(second), "LockMoveX", "1");
    let _ = s.execute("shape.move", &json!({"ids": [first, second], "dx": -0.5, "dy": 0.0}));
    assert!(near(size(&mut s).0, 16.5), "a shape its lock keeps on the sheet holds it: {:?}", size(&mut s));
}

#[test]
fn a_guarded_size_and_a_guarded_pin_keep_what_they_guard() {
    // The width is protected: the page keeps it, and loses the sheet at the top.
    let (mut s, _, second) = two_sheets();
    let top = drop_at(&mut s, 4.0, 15.0);
    set_cell(&mut s, None, "PageWidth", "GUARD(16.5 in)");
    delete(&mut s, &[second, top]);
    let (width, height) = size(&mut s);
    assert!(near(width, 16.5) && near(height, 11.0), "{width} by {height}");

    // The pin of a shape is protected, so the drawing cannot be carried: the sheet at the left stays, the one at the right goes, and so does the shape that was deleted.
    let mut s = upright();
    let held = drop_at(&mut s, 12.0, 5.0);
    let others = [drop_at(&mut s, 4.0, 5.0), drop_at(&mut s, 20.0, 5.0)];
    assert!(near(size(&mut s).0, 24.5), "{:?}", size(&mut s));
    set_cell(&mut s, Some(held), "PinX", "GUARD(12 in)");
    delete(&mut s, &others);
    assert!(near(pin(&s, held).0, 12.0), "{:?}", pin(&s, held));
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
    assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_page_with_too_many_shapes_to_carry_loses_sheets_at_the_right_and_the_top_only() {
    let mut s = upright();
    let left = drop_at(&mut s, 4.0, 5.0);
    let top = drop_at(&mut s, 12.0, 15.0);
    s.edit("test: a full second sheet", |doc| {
        let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
        let mut sheet = Sheet::default();
        for (name, value) in [("PinX", "12"), ("PinY", "5"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")] {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)).with_unit("IN"));
        }
        let sheet = Arc::new(sheet);
        for id in (1_000..).take(MAX_SHIFT_SHAPES + 1) {
            let mut shape = Shape::new(id);
            shape.sheet = Arc::clone(&sheet);
            page.shapes.push(Arc::new(shape));
        }
        Ok(())
    })
    .unwrap();
    let was = size(&mut s);
    assert!(near(was.0, 16.5) && near(was.1, 21.5), "{was:?}");
    delete(&mut s, &[left, top]);
    let now = size(&mut s);
    assert!(near(now.0, 16.5), "the left sheet holds nothing and stays, as nothing can be carried: {now:?}");
    assert!(near(now.1, 11.0), "the top one goes: {now:?}");
}

#[test]
fn a_background_page_changes_by_its_own_auto_size_only() {
    let mut s = blank_session();
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    let back = id_of(&run(&mut s, "page.add", json!({"background": true, "name": "Back"})));
    run(&mut s, "page.background", json!({"page": 1, "background": back}));
    run(&mut s, "page.orientation", json!({"page": back, "orientation": "portrait"}));
    run(&mut s, "page.size", json!({"page": back, "width": 16.5, "height": 11.0}));
    auto_size(&mut s, true);
    let width = |s: &mut Session, page: u32| run(s, "page.setup", json!({"page": page}))["width"].as_f64().unwrap();
    let drop_on = |s: &mut Session, page: u32, x: f64| id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": 5.0})));
    let shape = drop_on(&mut s, back, 12.0);
    run(&mut s, "shape.delete", json!({"ids": [shape], "page": back}));
    assert!(near(width(&mut s, back), 16.5), "the page over it has Auto Size on, and this one has not");
    run(&mut s, "page.auto_size", json!({"page": back, "on": true}));
    assert!(near(width(&mut s, back), 8.5));
    let shape = drop_on(&mut s, back, 12.0);
    assert!(near(width(&mut s, back), 16.5));
    run(&mut s, "shape.delete", json!({"ids": [shape], "page": back}));
    assert!(near(width(&mut s, back), 8.5));
    assert!(near(width(&mut s, 1), 8.5));
}
