//! A part of a grouped shape from a master that a person moves or sizes keeps its share of the whole, so that it goes along
//! when the whole is sized. The master is a group 4 by 2 inches whose parts hold their place and size as formulas of it (vector V91), in a
//! drawing built here from the specifications' XML. Numbers are paper inches.

use diacraft_doc::{CellAddr, Document, Lookup, Owner};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::group::group_drawn::{double_width, set_cell};
use crate::draw::shapes::edit::{doc, num};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{check_session, run};

/// The instance of the master on the page, and its parts.
const GROUP: u32 = 10;
/// Fills the group.
const WHOLE: u32 = 11;
/// 1 by 1 with its pin at (1, 1): shares of the group's `Width` and `Height`.
const PART: u32 = 12;
/// 0.5 by 0.5 whose size the master holds as numbers, and a pin that is a share.
const FIXED: u32 = 13;
/// 1 by 0.5 whose width is the group's less 3 inches.
const MARGIN: u32 = 14;
/// Turned by a quarter turn: its `Width` is a share of the group's `Height`.
const TURNED: u32 = 15;
/// A line whose ends are shares of the group.
const LINE: u32 = 16;
/// 1 by 0.5 whose width and pin are shares of the group under `GUARD`.
const GUARDED: u32 = 17;
/// 3.75 by 0.5 whose width is the group's less a quarter of an inch.
const NEARLY_WHOLE: u32 = 18;

fn cells(pin_x: (&str, &str), pin_y: (&str, &str), width: (&str, &str), height: (&str, &str)) -> String {
    let cell = |name: &str, (value, formula): (&str, &str)| {
        if formula.is_empty() { format!(r#"<Cell N="{name}" V="{value}"/>"#) } else { format!(r#"<Cell N="{name}" V="{value}" F="{formula}"/>"#) }
    };
    format!(
        r#"{}{}{}{}<Cell N="LocPinX" V="0" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/>"#,
        cell("PinX", pin_x),
        cell("PinY", pin_y),
        cell("Width", width),
        cell("Height", height)
    )
}

/// The master 7: the group 5 with the parts 6 to 13.
fn master() -> String {
    let whole = shape(6, &cells(("2", "Sheet.5!Width*0.5"), ("1", "Sheet.5!Height*0.5"), ("4", "Sheet.5!Width*1"), ("2", "Sheet.5!Height*1")));
    let part = shape(7, &cells(("1", "Sheet.5!Width*0.25"), ("1", "Sheet.5!Height*0.5"), ("1", "Sheet.5!Width*0.25"), ("1", "Sheet.5!Height*0.5")));
    let fixed = shape(8, &cells(("3", "Sheet.5!Width*0.75"), ("0.5", ""), ("0.5", ""), ("0.5", "")));
    let margin = shape(9, &cells(("1.5", "Sheet.5!Width-2.5 in"), ("1.5", "Sheet.5!Height*0.75"), ("1", "Sheet.5!Width-3 in"), ("0.5", "")));
    let turned = shape(
        10,
        &format!(
            r#"{}<Cell N="Angle" V="1.5707963267949"/>"#,
            cells(("2", "Sheet.5!Width*0.5"), ("1", "Sheet.5!Height*0.5"), ("0.5", "Sheet.5!Height*0.25"), ("0.5", "Sheet.5!Width*0.125"))
        ),
    );
    let line = shape(
        11,
        r#"<Cell N="BeginX" V="0.4" F="Sheet.5!Width*0.1"/><Cell N="BeginY" V="0.2" F="Sheet.5!Height*0.1"/><Cell N="EndX" V="1.6" F="Sheet.5!Width*0.4"/><Cell N="EndY" V="0.2" F="Sheet.5!Height*0.1"/>
<Cell N="PinX" V="1" F="(BeginX+EndX)*0.5"/><Cell N="PinY" V="0.2" F="(BeginY+EndY)*0.5"/><Cell N="Width" V="1.2" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="0.6" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>"#,
    );
    let guarded = shape(12, &cells(("3", "GUARD(Sheet.5!Width*0.75)"), ("1.5", ""), ("1", "GUARD(Sheet.5!Width*0.25)"), ("0.5", "")));
    let nearly_whole = shape(13, &cells(("2", "Sheet.5!Width*0.5"), ("0.5", "Sheet.5!Height*0.25"), ("3.75", "Sheet.5!Width-0.25 in"), ("0.5", "")));
    shape_with(
        5,
        r#" Type="Group""#,
        &format!(
            r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="1"/><Cell N="Width" V="4"/><Cell N="Height" V="2"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="1" F="Height*0.5"/><Shapes>{whole}{part}{fixed}{margin}{turned}{line}{guarded}{nearly_whole}</Shapes>"#
        ),
    )
}

/// The page with one instance, its parts listed with the master's shapes they stand for; `flipped` mirrors the whole.
fn drawing(flipped: bool) -> Vec<u8> {
    let flip = if flipped { r#"<Cell N="FlipX" V="1"/>"# } else { "" };
    let listed: String = (6..=13).map(|of| format!(r#"<Shape ID="{}" MasterShape="{of}" Type="Shape"/>"#, of + 5)).collect();
    let instance =
        shape_with(GROUP, r#" Master="7" Type="Group""#, &format!(r#"<Cell N="PinX" V="5"/><Cell N="PinY" V="5"/>{flip}<Shapes>{listed}</Shapes>"#));
    VsdxBuilder::new().master(MasterSpec::new(7, "Split").shapes(&master())).page(PageSpec::new(1, "Page-1").shapes(&instance)).build()
}

fn opened(dir: &Dir, flipped: bool) -> Session {
    let path = dir.path("part.vsdx");
    std::fs::write(&path, drawing(flipped)).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The formula the shape holds itself in `name`: none for a cell it does not hold, and none for a number.
fn own(d: &Document, id: u32, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    match d.shape(&at).unwrap().sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(cell) => cell.formula.text().map(str::to_owned),
        _ => None,
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// `name` of shape `id` is `share` of the group's `side`, and holds `value`.
fn is_share(s: &Session, id: u32, name: &str, side: &str, share: f64, value: f64) {
    let formula = own(doc(s), id, name).unwrap_or_else(|| panic!("shape {id} holds no formula in {name}"));
    let factor = formula.strip_prefix(&format!("Sheet.{GROUP}!{side}*")).and_then(|rest| rest.parse::<f64>().ok());
    assert!(factor.is_some_and(|factor| near(factor, share)), "shape {id} {name}: {formula}, want {share} of {side}");
    assert!(near(num(doc(s), id, name), value), "shape {id} {name}: {}, want {value}", num(doc(s), id, name));
}

/// The formulas of the master stay in the cells: the part holds none of its own.
fn untouched(s: &Session, id: u32, names: &[&str]) {
    for name in names {
        assert_eq!(own(doc(s), id, name), None, "shape {id} {name} is as the master gives it");
    }
}

/// Writes the group's `Width` and `Height`, as in the ShapeSheet or as another program does: the parts go by their formulas. (`shape.resize`
/// also carries the numbers a part holds.)
fn size_whole(s: &mut Session, (width, height): (f64, f64)) {
    set_cell(s, GROUP, "Width", &format!("{width} in"));
    set_cell(s, GROUP, "Height", &format!("{height} in"));
}

fn moved(s: &mut Session, id: u32, dx: f64, dy: f64) {
    run(s, "shape.move", json!({"page": 1, "ids": [id], "dx": dx, "dy": dy}));
}

#[test]
fn a_part_moved_by_half_an_inch_goes_along_when_the_whole_is_made_twice_as_wide() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    moved(&mut s, PART, 0.5, 0.0);
    is_share(&s, PART, "PinX", "Width", 0.375, 1.5);
    untouched(&s, PART, &["PinY", "Width", "Height"]);
    size_whole(&mut s, (8.0, 2.0));
    assert!(near(num(doc(&s), PART, "Width"), 2.0) && near(num(doc(&s), PART, "PinX"), 3.0), "{}", num(doc(&s), PART, "PinX"));
    size_whole(&mut s, (4.0, 2.0));
    assert!(near(num(doc(&s), PART, "Width"), 1.0) && near(num(doc(&s), PART, "PinX"), 1.5), "{}", num(doc(&s), PART, "PinX"));
    // By a handle of the whole shape.
    double_width(&mut s, GROUP, false);
    assert!(near(num(doc(&s), PART, "Width"), 2.0) && near(num(doc(&s), PART, "PinX"), 3.0), "{}", num(doc(&s), PART, "PinX"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_part_moved_up_keeps_its_share_of_the_height() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    moved(&mut s, PART, 0.0, 0.25);
    is_share(&s, PART, "PinY", "Height", 0.625, 1.25);
    untouched(&s, PART, &["PinX", "Width", "Height"]);
    size_whole(&mut s, (4.0, 4.0));
    assert!(near(num(doc(&s), PART, "PinY"), 2.5) && near(num(doc(&s), PART, "Height"), 2.0));
}

#[test]
fn a_part_sized_by_its_right_handle_holds_its_width_and_pin_as_shares() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    // The group's lower left corner is at (3, 4) on the page, the part's at (3.5, 4.5).
    run(&mut s, "shape.resize", json!({"page": 1, "id": PART, "x": 3.5, "y": 4.5, "width": 1.5, "height": 1.0}));
    is_share(&s, PART, "Width", "Width", 0.375, 1.5);
    is_share(&s, PART, "PinX", "Width", 0.3125, 1.25);
    untouched(&s, PART, &["PinY", "Height"]);
    size_whole(&mut s, (8.0, 2.0));
    assert!(near(num(doc(&s), PART, "Width"), 3.0) && near(num(doc(&s), PART, "PinX"), 2.5));
}

#[test]
fn a_width_that_is_typed_stands_as_a_number() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    run(&mut s, "shape.size", json!({"page": 1, "ids": [PART], "width": 1.5}));
    assert_eq!(own(doc(&s), PART, "Width"), None, "a number");
    size_whole(&mut s, (8.0, 2.0));
    assert!(near(num(doc(&s), PART, "Width"), 1.5), "{}", num(doc(&s), PART, "Width"));
}

#[test]
fn a_part_of_a_flipped_instance_keeps_the_share_it_has_in_the_frame_of_the_group() {
    let dir = Dir::new();
    let mut s = opened(&dir, true);
    moved(&mut s, PART, 0.5, 0.0);
    is_share(&s, PART, "PinX", "Width", 0.125, 0.5);
    size_whole(&mut s, (8.0, 2.0));
    assert!(near(num(doc(&s), PART, "PinX"), 1.0) && near(num(doc(&s), PART, "Width"), 2.0));
}

#[test]
fn a_size_that_the_master_holds_as_a_number_stays_one_and_its_pin_is_a_share() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    moved(&mut s, FIXED, -0.5, 0.0);
    is_share(&s, FIXED, "PinX", "Width", 0.625, 2.5);
    untouched(&s, FIXED, &["Width", "Height"]);
    size_whole(&mut s, (8.0, 2.0));
    assert!(near(num(doc(&s), FIXED, "Width"), 0.5) && near(num(doc(&s), FIXED, "PinX"), 5.0));
}

#[test]
fn a_margin_of_the_masters_formula_becomes_a_share_when_its_cell_is_written() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    moved(&mut s, MARGIN, 0.5, 0.0);
    is_share(&s, MARGIN, "PinX", "Width", 0.5, 2.0);
    untouched(&s, MARGIN, &["Width", "PinY"]);
}

#[test]
fn a_part_turned_by_a_quarter_keeps_its_width_as_a_share_of_the_height() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    let c = shape_corners(doc(&s), 1, TURNED).expect("the part");
    run(&mut s, "shape.resize", json!({"page": 1, "id": TURNED, "x": c[0].0, "y": c[0].1, "width": 0.75, "height": 0.5}));
    is_share(&s, TURNED, "Width", "Height", 0.375, 0.75);
    size_whole(&mut s, (4.0, 4.0));
    assert!(near(num(doc(&s), TURNED, "Width"), 1.5), "{}", num(doc(&s), TURNED, "Width"));
}

#[test]
fn a_line_that_is_moved_or_has_an_end_dragged_keeps_its_ends_as_shares() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    moved(&mut s, LINE, 0.4, 0.0);
    is_share(&s, LINE, "BeginX", "Width", 0.2, 0.8);
    is_share(&s, LINE, "EndX", "Width", 0.5, 2.0);
    untouched(&s, LINE, &["BeginY", "EndY"]);
    // The group's lower left corner is at (3, 4): the end goes to (6, 4.5) on the page, (3, 0.5) in the group.
    run(&mut s, "connector.reconnect", json!({"page": 1, "id": LINE, "end": "end", "target": {"x": 6.0, "y": 4.5}}));
    is_share(&s, LINE, "EndX", "Width", 0.75, 3.0);
    is_share(&s, LINE, "EndY", "Height", 0.25, 0.5);
    size_whole(&mut s, (8.0, 2.0));
    assert!(near(num(doc(&s), LINE, "EndX"), 6.0) && near(num(doc(&s), LINE, "BeginX"), 1.6));
}

/// A second edit finds the shares of the first in the line's own cells: they are shares again with the new numbers.
#[test]
fn a_line_that_is_moved_a_second_time_keeps_its_ends_as_shares() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    moved(&mut s, LINE, 0.4, 0.0);
    moved(&mut s, LINE, 0.4, 0.0);
    is_share(&s, LINE, "BeginX", "Width", 0.3, 1.2);
    is_share(&s, LINE, "EndX", "Width", 0.6, 2.4);
}

#[test]
fn a_part_moved_and_saved_grows_in_the_file_that_is_opened_as_it_did_before() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    moved(&mut s, PART, 0.5, 0.0);
    let path = dir.path("moved.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    is_share(&t, PART, "PinX", "Width", 0.375, 1.5);
    size_whole(&mut t, (8.0, 2.0));
    assert!(near(num(doc(&t), PART, "Width"), 2.0) && near(num(doc(&t), PART, "PinX"), 3.0));
    assert_eq!(check_session(&t), Ok(()));
}

#[test]
fn a_move_of_a_part_is_one_undo_step() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    let before = crate::snapshot(&s);
    moved(&mut s, PART, 0.5, 0.25);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(crate::snapshot(&s).document, before.document);
    assert_eq!(num(doc(&s), WHOLE, "Width"), 4.0);
}

#[test]
fn a_guarded_width_and_pin_stay_the_masters_after_an_edit_of_their_part() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    // A `GUARD` keeps a number out of its cell, and the rest of the move happens.
    let was = num(doc(&s), GUARDED, "PinY");
    let r = run(&mut s, "shape.move", json!({"page": 1, "ids": [GUARDED], "dx": 0.25, "dy": 0.25}));
    assert_eq!(r["guarded"], json!([{"id": GUARDED, "cells": ["PinX"]}]), "{r}");
    assert!(near(num(doc(&s), GUARDED, "PinY"), was + 0.25), "{}", num(doc(&s), GUARDED, "PinY"));
    untouched(&s, GUARDED, &["PinX", "Width"]);
    // A turn writes no size and no pin: the cells stay, and the whole still carries them.
    run(&mut s, "shape.rotate", json!({"page": 1, "ids": [GUARDED], "by": 180}));
    untouched(&s, GUARDED, &["PinX", "Width"]);
    size_whole(&mut s, (8.0, 2.0));
    assert!(near(num(doc(&s), GUARDED, "Width"), 2.0) && near(num(doc(&s), GUARDED, "PinX"), 6.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_move_writes_the_pin_alone_so_a_size_with_a_margin_keeps_its_margin() {
    let dir = Dir::new();
    let mut s = opened(&dir, false);
    moved(&mut s, NEARLY_WHOLE, 0.5, 0.0);
    is_share(&s, NEARLY_WHOLE, "PinX", "Width", 0.625, 2.5);
    untouched(&s, NEARLY_WHOLE, &["PinY", "Width", "Height"]);
    assert!(near(num(doc(&s), NEARLY_WHOLE, "Width"), 3.75));
    size_whole(&mut s, (8.0, 2.0));
    assert!(near(num(doc(&s), NEARLY_WHOLE, "Width"), 7.75), "{}", num(doc(&s), NEARLY_WHOLE, "Width"));
    assert_eq!(check_session(&s), Ok(()));
}
