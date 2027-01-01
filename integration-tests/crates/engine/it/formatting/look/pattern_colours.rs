//! A switch to a fill pattern master (`shape.format` with `fill_pattern_master`): the marks of a master are the shape's second color, and between them the page shows,
//! so a second color that cannot be told from the page is replaced. The first color is left as it is.

use diacraft_doc::{FormulaSlot, Owner};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::{blank_session, run};

/// The rectangle of [`session`].
const BOX: u32 = 1;

/// A rectangle, and a fill pattern master `Dots` of one circle in the drawing.
fn session() -> (Session, u64) {
    let mut s = blank_session();
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]}));
    let id = run(&mut s, "pattern.new", json!({"kind": "fill", "name": "Dots"}))["id"].as_u64().unwrap();
    run(&mut s, "master.edit", json!({"master": "Dots"}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[4.0, 5.0], [4.25, 5.25]]}));
    run(&mut s, "master.close", json!({"update": true}));
    (s, id)
}

/// The value of the cell `name` of the rectangle, and whether it has a formula of its own that picks a color of the theme.
fn held(s: &Session, name: &str) -> (Option<String>, bool) {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), BOX).unwrap()).unwrap();
    let cell = shape.sheet.cell(name);
    let themed = cell.is_some_and(|c| matches!(&c.formula, FormulaSlot::Local(f) if f.source.contains("THEMEVAL")));
    (cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase()), themed)
}

fn switch(s: &mut Session, pattern: u64, more: Value) {
    let mut params = json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": pattern});
    for (key, value) in more.as_object().unwrap() {
        params[key] = value.clone();
    }
    run(s, "shape.format", params);
}

#[test]
fn a_second_color_that_cannot_be_told_from_the_white_page_is_replaced_and_the_first_is_left() {
    let (mut s, pattern) = session();
    run(&mut s, "shape.format", json!({"ids": [BOX], "fill": "#FFFF00", "fill_background": "#FFFFFF"}));
    let steps = s.history().unwrap().undo_len();
    switch(&mut s, pattern, json!({}));
    assert_eq!(held(&s, "FillBkgnd"), (Some("#c05046".to_owned()), true), "Accent 1 of the table, as a pick of the theme");
    assert_eq!(held(&s, "FillForegnd").0.as_deref(), Some("#ffff00"), "the first color is not written");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one undo step");
}

#[test]
fn a_second_color_that_can_be_told_from_the_page_stays() {
    let (mut s, pattern) = session();
    run(&mut s, "shape.format", json!({"ids": [BOX], "fill": "#FFFFFF", "fill_background": "#000000"}));
    switch(&mut s, pattern, json!({}));
    assert_eq!(held(&s, "FillBkgnd"), (Some("#000000".to_owned()), false));
    assert_eq!(held(&s, "FillForegnd").0.as_deref(), Some("#ffffff"));
}

#[test]
fn a_black_second_color_on_a_dark_page_is_replaced() {
    let (mut s, pattern) = session();
    run(&mut s, "page.design_background", json!({"design": "brackish-lintel"}));
    run(&mut s, "page.design_background_color", json!({"color": "#000000"}));
    run(&mut s, "shape.format", json!({"ids": [BOX], "fill_background": "#000000"}));
    switch(&mut s, pattern, json!({}));
    let (value, themed) = held(&s, "FillBkgnd");
    assert_ne!(value.as_deref(), Some("#000000"), "black cannot be told from the black page");
    assert!(themed, "a pick of the theme");
}

#[test]
fn a_call_that_names_the_second_color_is_not_overruled() {
    let (mut s, pattern) = session();
    switch(&mut s, pattern, json!({"fill_background": "#FFFFFF"}));
    assert_eq!(held(&s, "FillBkgnd"), (Some("#ffffff".to_owned()), false));
}

#[test]
fn a_shape_that_has_the_pattern_already_keeps_its_second_color() {
    let (mut s, pattern) = session();
    switch(&mut s, pattern, json!({"fill_background": "#FFFFFF"}));
    switch(&mut s, pattern, json!({}));
    assert_eq!(held(&s, "FillBkgnd"), (Some("#ffffff".to_owned()), false), "no switch");
}

#[test]
fn a_switch_from_a_hatch_to_a_master_looks_at_the_second_color() {
    let (mut s, pattern) = session();
    run(&mut s, "shape.format", json!({"ids": [BOX], "fill": "#000000", "fill_pattern": 3, "fill_background": "#FFFFFF"}));
    switch(&mut s, pattern, json!({}));
    assert_ne!(held(&s, "FillBkgnd").0.as_deref(), Some("#ffffff"), "the marks of a master are the second color");
    assert_eq!(held(&s, "FillForegnd").0.as_deref(), Some("#000000"));
}

/// The hatches of numbers 2 to 24 keep their rule: the marks are the first color, written where it cannot be told from the second.
#[test]
fn a_switch_to_a_hatch_is_as_it_was() {
    let (mut s, _) = session();
    run(&mut s, "shape.format", json!({"ids": [BOX], "fill": "#FFFFFF", "fill_background": "#FFFFFF"}));
    run(&mut s, "shape.format", json!({"ids": [BOX], "fill_pattern": 3}));
    assert_eq!(held(&s, "FillForegnd"), (Some("#c05046".to_owned()), true));
    assert_eq!(held(&s, "FillBkgnd").0.as_deref(), Some("#ffffff"));
}
