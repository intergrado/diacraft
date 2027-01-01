//! The Placement tab's box *Do not allow other shapes to move this shape away on drop*: flag 2 of
//! `ShapeFixedCode`, beside flag 1 that *Do not move during placement* writes, every other flag kept.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::protect::protect::box_at;
use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};

fn read(s: &mut Session, id: u32) -> Json {
    run(s, "shape.behavior", json!({"ids": [id]}))["shapes"][0].clone()
}

/// What the two boxes of `ShapeFixedCode` read: `(do_not_move, no_move_on_drop)`.
fn boxes(s: &mut Session, id: u32) -> (Json, Json) {
    let got = read(s, id);
    (got["do_not_move"].clone(), got["no_move_on_drop"].clone())
}

fn set(s: &mut Session, id: u32, mut params: Json) -> Json {
    params["ids"] = json!([id]);
    run(s, "shape.set_behavior", params)
}

/// The number the shape's own `ShapeFixedCode` holds.
fn own(d: &Document, id: u32) -> Option<f64> {
    let shape = d.shape(&d.find_shape(Owner::Page(1), id)?)?;
    shape.sheet.cell("ShapeFixedCode")?.value.as_ref()?.number()
}

fn put(s: &mut Session, id: u32, value: u32) {
    s.edit("test cell", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).expect("the shape"));
        d.write_cell(&sheet, &CellAddr::direct("ShapeFixedCode"), CellEdit::Value(CellValue::from_text(&value.to_string())), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

#[test]
fn the_box_writes_flag_2_and_keeps_every_other() {
    let mut s = blank_session();
    let id = box_at(&mut s, 2.0, 2.0);
    put(&mut s, id, 160);
    assert_eq!(boxes(&mut s, id), (json!(false), json!(false)));
    assert_eq!(set(&mut s, id, json!({"no_move_on_drop": true}))["changed"], json!(1));
    assert_eq!(own(doc(&s), id), Some(162.0));
    assert_eq!(boxes(&mut s, id), (json!(false), json!(true)));
    let steps = snapshot(&s).undo_steps;
    assert_eq!(set(&mut s, id, json!({"no_move_on_drop": true}))["changed"], json!(0));
    assert_eq!(snapshot(&s).undo_steps, steps, "the same again is no step");
    set(&mut s, id, json!({"no_move_on_drop": false}));
    assert_eq!(own(doc(&s), id), Some(160.0));
}

#[test]
fn both_boxes_at_once_add_both_flags_in_one_step() {
    let mut s = blank_session();
    let id = box_at(&mut s, 2.0, 2.0);
    put(&mut s, id, 160);
    let steps = snapshot(&s).undo_steps;
    set(&mut s, id, json!({"do_not_move": true, "no_move_on_drop": true}));
    assert_eq!((own(doc(&s), id), snapshot(&s).undo_steps), (Some(163.0), steps + 1));
    set(&mut s, id, json!({"do_not_move": false, "no_move_on_drop": false}));
    assert_eq!(own(doc(&s), id), Some(160.0));
}

#[test]
fn a_shape_reads_what_its_master_holds_and_unticking_writes_a_local_value() {
    let master = MasterBuilder::new().name("Held").shape(ShapeBuilder::new(1).cell("ShapeFixedCode", "3"));
    let built = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1))).build();
    let mut s = blank_session();
    s.edit("Open", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    assert_eq!(boxes(&mut s, 10), (json!(true), json!(true)));
    assert_eq!(own(doc(&s), 10), None, "the master holds it");
    set(&mut s, 10, json!({"no_move_on_drop": false}));
    assert_eq!(own(doc(&s), 10), Some(1.0));
    assert_eq!(boxes(&mut s, 10), (json!(true), json!(false)));
    set(&mut s, 10, json!({"do_not_move": false}));
    assert_eq!(own(doc(&s), 10), Some(0.0));
}

#[test]
fn the_flag_is_read_back_from_all_three_file_types() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let id = box_at(&mut s, 2.0, 2.0);
        set(&mut s, id, json!({"do_not_move": true, "no_move_on_drop": true}));
        let path = dir.path(&format!("fixed.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        let shape = doc(&again).pages.get(0).expect("the page").shapes.iter().next().expect("the box").id;
        assert_eq!(boxes(&mut again, shape), (json!(true), json!(true)), "{extension}");
    }
}
