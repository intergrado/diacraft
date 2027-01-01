//! A copy whose pin or line end is protected by a formula keeps that cell as it is, and moves the free cells.

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::{ClipboardOffer, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_shapes::fragment_of;
use crate::draw::copy::paste_scale::page_at;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-6;
const GUARDED_X: &str = "GUARD(3 in)";

fn letter_page() -> PageBuilder {
    PageBuilder::new().cell("PageWidth", "8.5").cell("PageHeight", "11")
}

fn boxed(id: u32, x: f64, y: f64) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .cell("PinX", &x.to_string())
        .cell("PinY", &y.to_string())
        .cell("Width", "1")
        .cell("Height", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
}

fn guarded_x(id: u32, x: f64, y: f64) -> ShapeBuilder {
    boxed(id, x, y).formula("PinX", GUARDED_X, "3")
}

fn session_of(doc: Document) -> Session {
    Session::with_test_document(doc).unwrap()
}

fn ids_of(result: &Json) -> Vec<u32> {
    result["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn shape_at(d: &Document, page: u32, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"))
}

fn own_cell(d: &Document, page: u32, id: u32, name: &str) -> Option<(Option<String>, Option<f64>)> {
    let at = shape_at(d, page, id);
    let shape = d.shape(&at)?;
    let cell = shape.sheet.cell(name)?;
    let number = Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(name))
        .and_then(|found| found.value.cell)
        .and_then(|cell| cell.value.as_ref())
        .and_then(|value| value.number());
    Some((cell.formula.text().map(str::to_owned), number))
}

fn number(d: &Document, page: u32, id: u32, name: &str) -> f64 {
    own_cell(d, page, id, name).and_then(|(_, value)| value).unwrap_or_else(|| panic!("shape {id} on page {page} has no number {name}"))
}

fn resolved_cell(d: &Document, page: u32, id: u32, name: &str) -> Option<(Option<String>, Option<f64>, bool)> {
    let at = shape_at(d, page, id);
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(name))?;
    let cell = found.formula.cell;
    let formula = cell.and_then(|cell| cell.formula.text()).map(str::to_owned);
    let guarded = cell.is_some_and(Cell::is_guarded);
    let number = found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number());
    Some((formula, number, guarded))
}

#[track_caller]
fn assert_guarded_at(what: &str, s: &Session, id: u32, x: f64, y: f64) {
    let d = doc(s);
    let (formula, pin_x) = own_cell(d, 1, id, "PinX").unwrap_or_else(|| panic!("{what}: shape {id} has no PinX"));
    assert_eq!(formula.as_deref(), Some(GUARDED_X), "{what}: PinX formula");
    assert!((pin_x.unwrap_or(f64::NAN) - x).abs() < TOL, "{what}: PinX value {:?}, want {x}", pin_x);
    assert!((number(d, 1, id, "PinY") - y).abs() < TOL, "{what}: PinY value {}, want {y}", number(d, 1, id, "PinY"));
}

fn assert_unguarded_at(what: &str, s: &Session, id: u32, x: f64, y: f64) {
    let d = doc(s);
    assert!((number(d, 1, id, "PinX") - x).abs() < TOL, "{what}: PinX value {}, want {x}", number(d, 1, id, "PinX"));
    assert!((number(d, 1, id, "PinY") - y).abs() < TOL, "{what}: PinY value {}, want {y}", number(d, 1, id, "PinY"));
}

#[test]
fn paste_and_duplicate_keep_a_guarded_pin_and_step_the_other_cell() {
    let built = DocBuilder::new().page(1, letter_page().shape(guarded_x(1, 3.0, 6.625))).build();
    let mut s = session_of(built);
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let first = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_guarded_at("first paste", &s, first[0], 3.0, 6.295);
    let second = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_guarded_at("second paste", &s, second[0], 3.0, 5.965);
    let duplicate = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [second[0]]})));
    assert_guarded_at("duplicate", &s, duplicate[0], 3.0, 5.635);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_cut_shape_pasted_at_the_pointer_keeps_its_guarded_pin_and_moves_the_other() {
    let built = DocBuilder::new().page(1, letter_page().shape(guarded_x(1, 3.0, 6.625))).build();
    let mut s = session_of(built);
    run(&mut s, "edit.cut", json!({"ids": [1]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({"x": 6.4, "y": 4.3})));
    assert_guarded_at("paste at the pointer", &s, pasted[0], 3.0, 4.3);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_with_both_pins_guarded_pastes_and_duplicates_on_its_original() {
    let shape = boxed(1, 3.0, 5.0).formula("PinX", "GUARD(3 in)", "3").formula("PinY", "GUARD(5 in)", "5");
    let built = DocBuilder::new().page(1, letter_page().shape(shape)).build();
    let mut s = session_of(built);
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})));
    let d = doc(&s);
    assert_eq!(own_cell(d, 1, pasted[0], "PinX").and_then(|(formula, _)| formula).as_deref(), Some("GUARD(3 in)"));
    assert_eq!(own_cell(d, 1, pasted[0], "PinY").and_then(|(formula, _)| formula).as_deref(), Some("GUARD(5 in)"));
    assert!((number(d, 1, pasted[0], "PinX") - 3.0).abs() < TOL);
    assert!((number(d, 1, pasted[0], "PinY") - 5.0).abs() < TOL);
    let duplicate = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [1]})));
    let d = doc(&s);
    assert_eq!(own_cell(d, 1, duplicate[0], "PinX").and_then(|(formula, _)| formula).as_deref(), Some("GUARD(3 in)"));
    assert_eq!(own_cell(d, 1, duplicate[0], "PinY").and_then(|(formula, _)| formula).as_deref(), Some("GUARD(5 in)"));
    assert!((number(d, 1, duplicate[0], "PinX") - 3.0).abs() < TOL);
    assert!((number(d, 1, duplicate[0], "PinY") - 5.0).abs() < TOL);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn three_shapes_move_together_and_only_the_guarded_pin_stays() {
    let page = letter_page().shape(guarded_x(1, 3.0, 6.5)).shape(boxed(2, 5.0, 4.0)).shape(boxed(3, 7.0, 3.0));
    let mut s = session_of(DocBuilder::new().page(1, page).build());
    run(&mut s, "edit.copy", json!({"ids": [1, 2, 3]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_guarded_at("the first shape", &s, pasted[0], 3.0, 6.17);
    assert_unguarded_at("the second shape", &s, pasted[1], 5.33, 3.67);
    assert_unguarded_at("the third shape", &s, pasted[2], 7.33, 2.67);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_paste_on_another_page_keeps_a_guarded_pin_and_steps_the_other() {
    let second = letter_page();
    let built = DocBuilder::new().page(1, letter_page().shape(guarded_x(1, 3.0, 4.0))).page(2, second).build();
    let mut s = session_of(built);
    run(&mut s, "edit.copy", json!({"ids": [1], "page": 1}));
    let first = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})));
    let d = doc(&s);
    assert_eq!(own_cell(d, 2, first[0], "PinX").and_then(|(formula, _)| formula).as_deref(), Some(GUARDED_X));
    assert!((number(d, 2, first[0], "PinX") - 3.0).abs() < TOL);
    assert!((number(d, 2, first[0], "PinY") - 4.0).abs() < TOL);
    let second_paste = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})));
    let d = doc(&s);
    assert_eq!(own_cell(d, 2, second_paste[0], "PinX").and_then(|(formula, _)| formula).as_deref(), Some(GUARDED_X));
    assert!((number(d, 2, second_paste[0], "PinX") - 3.0).abs() < TOL);
    assert!((number(d, 2, second_paste[0], "PinY") - 3.67).abs() < TOL);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_duplicate_of_a_line_with_a_guarded_begin_keeps_it_and_moves_the_free_ends() {
    let line = ShapeBuilder::new(1)
        .formula("BeginX", "GUARD(1 in)", "1")
        .cell("BeginY", "2")
        .cell("EndX", "5")
        .cell("EndY", "4")
        .formula("PinX", "(BeginX+EndX)/2", "3")
        .formula("PinY", "(BeginY+EndY)/2", "3");
    let mut s = session_of(DocBuilder::new().page(1, letter_page().shape(line)).build());
    let copy = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [1]})));
    let d = doc(&s);
    let (formula, begin_x) = own_cell(d, 1, copy[0], "BeginX").unwrap();
    assert_eq!(formula.as_deref(), Some("GUARD(1 in)"));
    assert!((begin_x.unwrap_or(f64::NAN) - 1.0).abs() < TOL);
    assert!((number(d, 1, copy[0], "BeginY") - 1.67).abs() < TOL);
    assert!((number(d, 1, copy[0], "EndX") - 5.33).abs() < TOL);
    assert!((number(d, 1, copy[0], "EndY") - 3.67).abs() < TOL);
    assert!((number(d, 1, copy[0], "PinX") - 3.165).abs() < TOL);
    assert!((number(d, 1, copy[0], "PinY") - 2.67).abs() < TOL);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn one_undo_takes_back_a_paste_with_a_guarded_pin() {
    let built = DocBuilder::new().page(1, letter_page().shape(guarded_x(1, 3.0, 6.625))).build();
    let mut s = session_of(built);
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let before = snapshot(&s);
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_guarded_at("the paste", &s, pasted[0], 3.0, 6.295);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_guarded_piny_keeps_y_and_lets_x_follow() {
    let shape = boxed(1, 3.0, 6.625).formula("PinY", "GUARD(6.625 in)", "6.625");
    let mut s = session_of(DocBuilder::new().page(1, letter_page().shape(shape)).build());
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({"x": 5.5, "y": 4.3})));
    let d = doc(&s);
    let (formula, pin_y, guarded) = resolved_cell(d, 1, pasted[0], "PinY").unwrap();
    assert_eq!(formula.as_deref(), Some("GUARD(6.625 in)"));
    assert!(guarded);
    assert!((pin_y.unwrap_or(f64::NAN) - 6.625).abs() < TOL);
    assert!((number(d, 1, pasted[0], "PinX") - 5.5).abs() < TOL);
    let duplicate = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [1]})));
    let d = doc(&s);
    let (formula, pin_y, _) = resolved_cell(d, 1, duplicate[0], "PinY").unwrap();
    assert_eq!(formula.as_deref(), Some("GUARD(6.625 in)"));
    assert!((pin_y.unwrap_or(f64::NAN) - 6.625).abs() < TOL);
    assert!((number(d, 1, duplicate[0], "PinX") - 3.33).abs() < TOL);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_guard_the_master_holds_is_kept_by_the_copy() {
    let master = MasterBuilder::new().shape(
        ShapeBuilder::new(5)
            .formula("PinX", GUARDED_X, "3")
            .cell("PinY", "2")
            .cell("Width", "1")
            .cell("Height", "1")
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5"),
    );
    let page = letter_page().shape(ShapeBuilder::new(10).master(1).cell("PinY", "6.625"));
    let built = DocBuilder::new().master(1, master).page(1, page).build();
    let mut s = session_of(built);
    let (formula, value, guarded) = resolved_cell(doc(&s), 1, 10, "PinX").unwrap();
    assert_eq!(formula.as_deref(), Some(GUARDED_X));
    assert!((value.unwrap_or(f64::NAN) - 3.0).abs() < TOL);
    assert!(guarded);
    run(&mut s, "edit.copy", json!({"ids": [10]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({"x": 5.5, "y": 4.3})));
    let d = doc(&s);
    let (formula, value, guarded) = resolved_cell(d, 1, pasted[0], "PinX").unwrap();
    assert_eq!(formula.as_deref(), Some(GUARDED_X), "the copy keeps the master's formula");
    assert!((value.unwrap_or(f64::NAN) - 3.0).abs() < TOL, "the copy keeps the master's number");
    assert!(guarded, "the copy inherits the guard");
    assert!((number(d, 1, pasted[0], "PinY") - 4.3).abs() < TOL);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_guarded_page_width_formula_stands_by_the_page_the_copy_is_on() {
    let shape = boxed(1, 3.0, 6.625).formula("PinX", "GUARD(ThePage!PageWidth*0.5)", "4.25");
    let wide = PageBuilder::new().cell("PageWidth", "16").cell("PageHeight", "11").cell("DrawingResizeType", "2");
    let built = DocBuilder::new().page(1, letter_page().shape(shape)).page(2, wide).build();
    let mut s = session_of(built);
    run(&mut s, "edit.copy", json!({"ids": [1], "page": 1}));
    let here = ids_of(&run(&mut s, "edit.paste", json!({"x": 2.0, "y": 3.0})));
    let d = doc(&s);
    let (formula, value, _) = resolved_cell(d, 1, here[0], "PinX").unwrap();
    assert_eq!(formula.as_deref(), Some("GUARD(ThePage!PageWidth*0.5)"));
    assert!((value.unwrap_or(f64::NAN) - 4.25).abs() < TOL);
    let there = ids_of(&run(&mut s, "edit.paste", json!({"page": 2, "x": 2.0, "y": 3.0})));
    let d = doc(&s);
    let (formula, value, guarded) = resolved_cell(d, 2, there[0], "PinX").unwrap();
    assert_eq!(formula.as_deref(), Some("GUARD(ThePage!PageWidth*0.5)"));
    assert!((value.unwrap_or(f64::NAN) - 8.0).abs() < TOL, "half of the page it is on: {value:?}");
    assert!(guarded);
    assert!((number(d, 2, there[0], "PinY") - 3.0).abs() < TOL);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_guarded_page_width_formula_is_worked_out_at_the_old_place_on_another_page() {
    let shape = boxed(1, 3.0, 6.625).formula("PinX", "GUARD(ThePage!PageWidth*0.5)", "4.25");
    let wide = PageBuilder::new().cell("PageWidth", "16").cell("PageHeight", "11").cell("DrawingResizeType", "2");
    let built = DocBuilder::new().page(1, letter_page().shape(shape)).page(2, wide).build();
    let mut s = session_of(built);
    run(&mut s, "edit.copy", json!({"ids": [1], "page": 1}));
    let there = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})));
    let d = doc(&s);
    let (formula, value, guarded) = resolved_cell(d, 2, there[0], "PinX").unwrap();
    assert_eq!(formula.as_deref(), Some("GUARD(ThePage!PageWidth*0.5)"));
    assert!(guarded);
    assert!((value.unwrap_or(f64::NAN) - 8.0).abs() < TOL, "half of the page it is on: {value:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_copied_out_of_a_turned_group_keeps_its_guarded_pin_and_a_guarded_angle() {
    for guard_angle in [false, true] {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "rectangle", 2.0, 4.0);
        let b = drop_shape(&mut s, "rectangle", 5.0, 4.0);
        let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
        run(&mut s, "shape.rotate", json!({"ids": [g], "by": 30.0}));
        let turn = number(doc(&s), 1, g, "Angle");
        run(&mut s, "sheet.set_cell", json!({"id": a, "cell": "PinX", "formula": "GUARD(1 in)", "force": true}));
        if guard_angle {
            run(&mut s, "sheet.set_cell", json!({"id": a, "cell": "Angle", "formula": "GUARD(0 deg)", "force": true}));
        }
        run(&mut s, "edit.copy", json!({"ids": [a]}));
        let copy = ids_of(&run(&mut s, "edit.paste", json!({})))[0];
        let d = doc(&s);
        let (formula, pin_x, guarded) = resolved_cell(d, 1, copy, "PinX").unwrap();
        assert_eq!(formula.as_deref(), Some("GUARD(1 in)"), "guard_angle {guard_angle}");
        assert!(guarded);
        assert!((pin_x.unwrap_or(f64::NAN) - 1.0).abs() < TOL);
        let angle = number(d, 1, copy, "Angle");
        if guard_angle {
            assert!((angle - 0.0).abs() < TOL, "the guarded angle is not turned: {angle}");
            let (formula, _, _) = resolved_cell(d, 1, copy, "Angle").unwrap();
            assert_eq!(formula.as_deref(), Some("GUARD(0 deg)"));
        } else {
            assert!((angle - turn).abs() < TOL, "the copy is turned: {angle}, group {turn}");
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_guarded_pin_and_number_keep_in_another_drawing() {
    let mut source = session_of(DocBuilder::new().page(1, letter_page().shape(guarded_x(1, 3.0, 6.625))).build());
    run(&mut source, "edit.copy", json!({"ids": [1]}));
    let bytes = fragment_of(&source);
    let mut dest = session_of(DocBuilder::new().page(1, letter_page()).build());
    dest.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap();
    let copy = ids_of(&run(&mut dest, "edit.paste", json!({"x": 5.5, "y": 4.3})))[0];
    let d = doc(&dest);
    let (formula, value, guarded) = resolved_cell(d, 1, copy, "PinX").unwrap();
    assert_eq!(formula.as_deref(), Some(GUARDED_X));
    assert!(guarded);
    assert!((value.unwrap_or(f64::NAN) - 3.0).abs() < TOL);
    assert!((number(d, 1, copy, "PinY") - 4.3).abs() < TOL);
    assert_eq!(check_session(&dest), Ok(()));
}

#[test]
fn a_guarded_pin_stays_on_a_page_of_another_scale_and_the_size_follows_its_rule() {
    let shape = ShapeBuilder::new(1)
        .formula("PinX", GUARDED_X, "3")
        .cell("PinY", "6.625")
        .cell("Width", "2")
        .cell("Height", "1")
        .formula("LocPinX", "Width*0.5", "1")
        .formula("LocPinY", "Height*0.5", "0.5");
    let mut s = session_of(DocBuilder::new().page(1, letter_page().shape(shape)).build());
    let page = page_at(&mut s, &json!({"preset": "metric_1_50"}));
    run(&mut s, "edit.copy", json!({"ids": [1], "page": 1}));
    let copy = ids_of(&run(&mut s, "edit.paste", json!({"page": page, "x": 4.0, "y": 3.0})))[0];
    let d = doc(&s);
    let (formula, pin_x, guarded) = resolved_cell(d, page, copy, "PinX").unwrap();
    assert_eq!(formula.as_deref(), Some(GUARDED_X));
    assert!(guarded);
    assert!((pin_x.unwrap_or(f64::NAN) - 3.0).abs() < TOL);
    assert!((number(d, page, copy, "Width") - 100.0).abs() < TOL);
    assert!((number(d, page, copy, "Height") - 50.0).abs() < TOL);
    assert!((number(d, page, copy, "PinY") - 150.0).abs() < TOL);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn undo_takes_each_paste_with_a_guarded_pin_away_and_a_third_paste_steps_on() {
    let built = DocBuilder::new().page(1, letter_page().shape(guarded_x(1, 3.0, 6.625))).build();
    let mut s = session_of(built);
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let before = snapshot(&s).document;
    let first = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_guarded_at("first paste", &s, first[0], 3.0, 6.295);
    let after_first = snapshot(&s).document;
    let second = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_guarded_at("second paste", &s, second[0], 3.0, 5.965);
    let after_second = snapshot(&s).document;
    let third = ids_of(&run(&mut s, "edit.paste", json!({})));
    assert_guarded_at("third paste", &s, third[0], 3.0, 5.635);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, after_second);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, after_first);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_move_and_a_drag_hold_a_guarded_pin_and_move_the_rest_and_a_group_still_refuses_it() {
    let built = DocBuilder::new().page(1, letter_page().shape(guarded_x(1, 3.0, 6.625))).build();
    let mut s = session_of(built);
    // A held cell is held, the rest of the move happens, and the answer lists the cell.
    let held = json!([{"id": 1, "cells": ["PinX"]}]);
    for params in [json!({"ids": [1], "dx": 0.33, "dy": -0.33}), json!({"ids": [1], "dx": 0.33, "dy": -0.33, "zoom": 96.0})] {
        let y = number(doc(&s), 1, 1, "PinY");
        let answer = run(&mut s, "shape.move", params.clone());
        assert_eq!(answer["guarded"], held, "{params}");
        assert_eq!(answer["moved"], 1, "{params}");
        assert!((number(doc(&s), 1, 1, "PinX") - 3.0).abs() < TOL, "{params}: the held pin stays");
        assert!(number(doc(&s), 1, 1, "PinY") < y - 0.2, "{params}: the free pin moved down");
        assert_eq!(own_cell(doc(&s), 1, 1, "PinX").and_then(|(formula, _)| formula).as_deref(), Some(GUARDED_X), "{params}");
        run(&mut s, "edit.undo", json!({}));
    }
    // Only the held cell would change: nothing is written and there is no undo step.
    let before = snapshot(&s).document;
    let answer = run(&mut s, "shape.move", json!({"ids": [1], "dx": 0.33, "dy": 0.0, "keys": true}));
    assert_eq!(answer["guarded"], held);
    assert_eq!(answer["moved"], 0);
    assert_eq!(snapshot(&s).document, before, "nothing changed");
    // Grouping is not one of the acts: it refuses in the words of a drag.
    let e = s.execute("shape.group", &json!({"ids": [1]})).expect_err("the group is refused");
    assert!(e.to_string().contains("`PinX` is protected by GUARD and cannot be changed by a drag"), "{e}");
    assert_eq!(snapshot(&s).document, before, "nothing changed");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_copy_keeps_its_guarded_formula_in_a_saved_vsdx() {
    let built = DocBuilder::new().page(1, letter_page().shape(guarded_x(1, 3.0, 6.625))).build();
    let mut s = session_of(built);
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({})));
    let dir = Dir::new();
    let path = dir.path("guarded.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let (file, _) = diacraft_vsdx::read(&dir.read("guarded.vsdx"), &diacraft_vsdx::Limits::default()).unwrap();
    let (formula, value) = own_cell(&file, 1, pasted[0], "PinX").unwrap_or_else(|| panic!("the saved copy has no PinX"));
    assert_eq!(formula.as_deref(), Some(GUARDED_X));
    assert!((value.unwrap_or(f64::NAN) - 3.0).abs() < TOL);
}
