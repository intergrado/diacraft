//! A page that says nothing of Auto Size has it on: it grows as one that says 1, one Undo takes the growth back with its edit, opening changes
//! nothing, and one press of Auto Size turns it off. A master's window keeps the size of its page.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::draw::container::document_marks::drawing_parts;
use crate::draw::shapes::edit::{doc, id_of};
use crate::sheetview::sheet_cross_pages::session_of;
use crate::support::native_common::Dir;
use crate::{run, sideways_session, snapshot};

const CELL: &str = "DrawingResizeType";

/// A session whose page is Letter held in landscape, with two rectangles, and says `said` of Auto Size (nothing for `None`). → the session and the `ID` of the one that the test moves; the other holds
/// the first sheet, which a page that grows would else lose as its last shape goes to the next.
fn page_saying(said: Option<&str>) -> (Session, u32) {
    let mut s = sideways_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}));
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})));
    say(&mut s, said);
    (s, id)
}

/// Writes `said` in the page's cell, or takes the cell off.
fn say(s: &mut Session, said: Option<&str>) {
    s.edit("Test edit", |d| {
        let page = d.pages.get(0).map(|page| page.id).unwrap();
        let mut sheet = d.counted_mut(&SheetRef::Page(page)).unwrap();
        sheet.remove_cell(&CellAddr::direct(CELL));
        if let Some(value) = said {
            sheet.set_cell(&CellAddr::direct(CELL), Cell::constant(Value::from_text(value))).unwrap();
        }
        Ok(())
    })
    .unwrap();
}

/// What the first page holds in the cell `name`.
fn page_cell<'d>(d: &'d Document, name: &str) -> Option<&'d str> {
    d.pages.get(0).and_then(|page| page.sheet.cell(name)).and_then(|cell| cell.value.as_ref()).map(Value::text)
}

fn width(s: &Session) -> f64 {
    page_cell(doc(s), "PageWidth").unwrap().parse().unwrap()
}

fn move_right(s: &mut Session, id: u32) {
    run(s, "shape.move", json!({"ids": [id], "dx": 10.0, "dy": 0.0}));
}

#[test]
fn a_page_that_says_nothing_grows_as_one_that_says_1_and_one_undo_takes_it_back() {
    for (said, grows) in [(None, true), (Some("1"), true), (Some("0"), true), (Some("2"), false)] {
        let (mut s, id) = page_saying(said);
        move_right(&mut s, id);
        assert_eq!(width(&s) > 11.0, grows, "{said:?}: {}", width(&s));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!((width(&s), page_cell(doc(&s), CELL)), (11.0, said), "{said:?}");
    }
}

#[test]
fn one_press_of_auto_size_turns_it_off_and_it_stays_off_in_the_file() {
    let dir = Dir::new();
    let (mut s, id) = page_saying(None);
    run(&mut s, "page.auto_size", json!({"on": false}));
    assert_eq!(page_cell(doc(&s), CELL), Some("2"));
    let path = dir.path("off.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    move_right(&mut back, id);
    assert_eq!(width(&back), 11.0);
}

/// A page of 11.69 by 8.27 in on A4 held sideways, which says nothing of Auto Size.
#[test]
fn a_file_whose_page_says_nothing_opens_as_it_is_and_its_first_growth_is_one_sheet() {
    let dir = Dir::new();
    let (mut s, id) = page_saying(None);
    s.edit("Test edit", |d| {
        let page = d.pages.get(0).map(|page| page.id).unwrap();
        let mut sheet = d.counted_mut(&SheetRef::Page(page)).unwrap();
        for (name, value) in [("PageWidth", "11.69"), ("PageHeight", "8.27"), ("PaperKind", "9"), ("PrintPageOrientation", "2")] {
            sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text(value))).unwrap();
        }
        Ok(())
    })
    .unwrap();
    let path = dir.path("v6.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert!(!back.is_dirty() && snapshot(&back).undo_steps == 0, "opening changes nothing");
    assert_eq!((width(&back), page_cell(doc(&back), CELL)), (11.69, None));
    let before = drawing_parts(&std::fs::read(&path).unwrap());
    run(&mut back, "file.save", json!({"force": true}));
    assert!(drawing_parts(&std::fs::read(&path).unwrap()) == before, "a save with no change");
    move_right(&mut back, id);
    assert!((width(&back) - 22.8829).abs() < 1e-3, "{}", width(&back));
    run(&mut back, "edit.undo", json!({}));
    assert_eq!(width(&back), 11.69);
}

/// The page of a master's window keeps its size where the master says nothing of Auto Size, and the master is given no cell for it.
#[test]
fn a_masters_window_does_not_grow_and_an_update_gives_the_master_no_cell() {
    let shape = ShapeBuilder::new(1).cell("Width", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5");
    let master = MasterBuilder::new().name("Card").shape(shape);
    let mut built = DocBuilder::new().master(1, master).page(1, PageBuilder::new()).build();
    let sheet = &mut Arc::make_mut(built.masters.get_mut(0).unwrap()).sheet;
    for (name, value) in [("PageWidth", "2"), ("PageHeight", "1")] {
        Arc::make_mut(sheet).cells.put(name, Cell::constant(Value::from_text(value)));
    }
    let mut s = session_of(built);
    run(&mut s, "master.edit", json!({"master": "Card"}));
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 20.0, "dy": 0.0}));
    assert_eq!((width(&s), page_cell(doc(&s), "PageHeight")), (2.0, Some("1")));
    run(&mut s, "master.close", json!({"update": true}));
    let held = &doc(&s).masters.get(0).unwrap().sheet;
    assert!(held.cell(CELL).is_none(), "{:?}", held.cell(CELL));
}
