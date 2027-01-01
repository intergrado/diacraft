//! **Styles** by command (`style.list`, `style.add`, `style.set`, `style.delete`, `style.apply`): what a style includes, what it is based on, what a shape that has it shows, and what
//! happens to its users when it is deleted.

use std::sync::Arc;

use diacraft_doc::{Document, Links, Owner, Style};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};

const TOL: f64 = 1.0e-6;

/// Every style the command lists, in its order.
fn styles(s: &mut Session) -> Vec<Value> {
    run(s, "style.list", json!({}))["styles"].as_array().unwrap().clone()
}

fn style(s: &mut Session, id: u32) -> Value {
    styles(s).into_iter().find(|v| v["id"] == json!(id)).unwrap_or_else(|| panic!("no style {id}"))
}

fn add(s: &mut Session, params: Value) -> u32 {
    u32::try_from(run(s, "style.add", params)["id"].as_u64().unwrap()).unwrap()
}

fn sheet_of_style(d: &Document, id: u32) -> Arc<diacraft_doc::Sheet> {
    Arc::clone(&d.styles.iter().find(|st| st.id == id).unwrap_or_else(|| panic!("no style {id}")).sheet)
}

fn style_cell(s: &Session, id: u32, name: &str) -> Option<f64> {
    sheet_of_style(doc(s), id).cell(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

fn links(s: &Session, shape: u32) -> Links {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), shape).unwrap();
    d.shape(&at).unwrap().sheet.links
}

/// The shape's own cell `name`, when it holds one with a formula.
fn local(s: &Session, shape: u32, name: &str) -> Option<String> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), shape).unwrap();
    d.shape(&at).unwrap().sheet.cell(name).map(|c| format!("{:?}", c.formula))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

#[track_caller]
fn refused(s: &mut Session, id: &str, params: Value, word: &str) {
    let before = snapshot(s);
    let error = s.execute(id, &params).map(|v| panic!("`{id}` {params} was not refused: {v}")).unwrap_err().to_string();
    assert!(error.contains(word), "`{id}` refused without `{word}`: {error}");
    assert!(snapshot(s) == before, "`{id}` changed something though refused");
}

// ---- making and changing ---------------------------------------------------------------------------------------------------------------

#[test]
fn a_new_style_includes_text_line_and_fill_and_is_based_on_the_root_in_one_step() {
    let mut s = blank_session();
    let steps = s.history().unwrap().undo_len();
    let id = add(&mut s, json!({"name": "Thick"}));
    let found = style(&mut s, id);
    assert_eq!(found["name"], json!("Thick"));
    assert_eq!(found["based_on"], json!(0));
    assert_eq!((found["text"].clone(), found["line"].clone(), found["fill"].clone()), (json!(true), json!(true), json!(true)));
    assert_eq!(found["hidden"], json!(false));
    assert_eq!(found["built_in"], json!(false));
    assert_eq!(style(&mut s, 0)["built_in"], json!(true));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Define Styles"));
    run(&mut s, "edit.undo", json!({}));
    assert!(styles(&mut s).iter().all(|v| v["id"] != json!(id)), "undo takes the style away");
}

#[test]
fn a_name_that_is_taken_or_too_long_and_a_parent_that_is_not_there_are_refused() {
    let mut s = blank_session();
    add(&mut s, json!({"name": "Thick"}));
    refused(&mut s, "style.add", json!({"name": "thick"}), "another style");
    refused(&mut s, "style.add", json!({"name": "No Style"}), "another style");
    refused(&mut s, "style.add", json!({"name": "x".repeat(1 << 20)}), "255");
    refused(&mut s, "style.add", json!({"name": "  "}), "255");
    refused(&mut s, "style.add", json!({"name": "New", "based_on": 999}), "999");
}

#[test]
fn a_style_is_not_based_on_itself_nor_on_one_that_is_based_on_it() {
    let mut s = blank_session();
    let a = add(&mut s, json!({"name": "A"}));
    let b = add(&mut s, json!({"name": "B", "based_on": a}));
    let c = add(&mut s, json!({"name": "C", "based_on": b}));
    refused(&mut s, "style.set", json!({"id": a, "based_on": a}), "based on itself");
    refused(&mut s, "style.set", json!({"id": a, "based_on": b}), "based on it");
    refused(&mut s, "style.set", json!({"id": a, "based_on": c}), "based on it");
    run(&mut s, "style.set", json!({"id": c, "based_on": a}));
    assert_eq!(style(&mut s, c)["based_on"], json!(a));
}

#[test]
fn what_a_style_includes_and_its_looks_are_cells_of_its_sheet() {
    let mut s = blank_session();
    let id = add(&mut s, json!({"name": "Lines", "includes_text": false, "includes_fill": false, "hidden": true}));
    let flags = ["EnableTextProps", "EnableLineProps", "EnableFillProps", "HideForApply"].map(|name| style_cell(&s, id, name));
    assert_eq!(flags, [Some(0.0), Some(1.0), Some(0.0), Some(1.0)]);
    run(&mut s, "style.set", json!({"id": id, "shape_format": {"weight": 3.0, "line": "#FF0000", "pattern": 2}}));
    assert!(near(style_cell(&s, id, "LineWeight").unwrap(), 3.0 / 72.0));
    assert_eq!(style_cell(&s, id, "LinePattern"), Some(2.0));
    run(&mut s, "style.set", json!({"id": id, "hidden": false, "includes_fill": true}));
    assert_eq!(style(&mut s, id)["hidden"], json!(false));
    assert_eq!(style(&mut s, id)["fill"], json!(true));
}

/// A rectangle drawn with the tool. It has no master.
fn drawn(s: &mut Session) -> u32 {
    let answer = run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn a_style_keeps_the_text_formats_it_is_given() {
    let mut s = blank_session();
    let id = add(&mut s, json!({"name": "Big"}));
    run(&mut s, "style.set", json!({"id": id, "text_format": {"size": 24, "bold": true}}));
    let shape = drawn(&mut s);
    run(&mut s, "shape.set_text", json!({"page": 1, "id": shape, "text": "Words"}));
    run(&mut s, "style.apply", json!({"id": id, "ids": [shape], "page": 1, "preserve": false}));
    let seen = run(&mut s, "shape.formatting", json!({"page": 1, "ids": [shape]}));
    let look = &seen["shapes"][0];
    assert_eq!(look["size"], json!(24.0), "{seen}");
    assert_eq!(look["bold"], json!(true), "{seen}");
}

// ---- applying --------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_style_is_given_for_what_it_includes_and_local_formatting_of_that_stays_or_goes() {
    let mut s = blank_session();
    let id = add(&mut s, json!({"name": "Lines", "includes_text": false, "includes_fill": false}));
    run(&mut s, "style.set", json!({"id": id, "shape_format": {"weight": 6.0}}));
    let shape = drawn(&mut s);
    run(&mut s, "shape.format", json!({"ids": [shape], "page": 1, "weight": 2.0, "fill": "#00FF00"}));
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "style.apply", json!({"id": id, "ids": [shape], "page": 1, "preserve": true}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Define Styles"));
    assert_eq!(links(&s, shape), Links { line: Some(id), fill: Some(0), text: Some(0) }, "a link for what the style includes");
    assert!(near(num(doc(&s), shape, "LineWeight"), 2.0 / 72.0), "local formatting stays");
    run(&mut s, "style.apply", json!({"name": "lines", "ids": [shape], "page": 1, "preserve": false}));
    assert_eq!(local(&s, shape, "LineWeight"), None, "local line formatting goes");
    assert!(local(&s, shape, "FillForegnd").is_some(), "and the fill's stays, which the style leaves out");
    assert!(near(num(doc(&s), shape, "LineWeight"), 6.0 / 72.0), "and the style shows");
}

#[test]
fn a_style_to_give_is_named_by_its_id_or_its_name_and_one_of_them() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    refused(&mut s, "style.apply", json!({"ids": [shape], "page": 1}), "one of id and name");
    refused(&mut s, "style.apply", json!({"id": 0, "name": "No Style", "ids": [shape], "page": 1}), "one of id and name");
    refused(&mut s, "style.apply", json!({"name": "Missing", "ids": [shape], "page": 1}), "Missing");
}

// ---- deleting --------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_deleted_style_gives_its_shapes_and_styles_to_its_parent_and_keeps_their_own_cells() {
    let mut s = blank_session();
    let a = add(&mut s, json!({"name": "A"}));
    run(&mut s, "style.set", json!({"id": a, "shape_format": {"weight": 4.0}}));
    let b = add(&mut s, json!({"name": "B", "based_on": a}));
    let c = add(&mut s, json!({"name": "C", "based_on": a}));
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "style.apply", json!({"id": a, "ids": [shape], "page": 1}));
    run(&mut s, "shape.format", json!({"ids": [shape], "page": 1, "fill": "#00FF00"}));
    let fill = local(&s, shape, "FillForegnd");
    let before = snapshot(&s);
    let answer = run(&mut s, "style.delete", json!({"id": a}));
    assert_eq!(answer["shapes"], json!(1), "{answer}");
    assert_eq!(answer["styles"], json!(2), "{answer}");
    assert!(styles(&mut s).iter().all(|v| v["id"] != json!(a)));
    assert_eq!(style(&mut s, b)["based_on"], json!(0));
    assert_eq!(style(&mut s, c)["based_on"], json!(0));
    assert_eq!(links(&s, shape), Links { line: Some(0), fill: Some(0), text: Some(0) });
    assert_eq!(local(&s, shape, "FillForegnd"), fill, "the shape keeps its own formatting");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Define Styles"));
    run(&mut s, "edit.undo", json!({}));
    assert!(s.document() == before.document.as_ref(), "one step gives all back");
}

#[test]
fn a_built_in_style_is_not_deleted() {
    let mut s = blank_session();
    refused(&mut s, "style.delete", json!({"id": 0}), "built-in");
    refused(&mut s, "style.delete", json!({"id": 77}), "77");
}

#[test]
fn styles_based_on_each_other_in_a_ring_are_listed_changed_and_deleted() {
    let mut s = blank_session();
    let a = add(&mut s, json!({"name": "A"}));
    let b = add(&mut s, json!({"name": "B", "based_on": a}));
    s.edit("test: a ring", |d| {
        let at = d.styles.iter().position(|st| st.id == a).unwrap();
        let style: &mut Style = Arc::make_mut(d.styles.get_mut(at).unwrap());
        Arc::make_mut(&mut style.sheet).links = Links { line: Some(b), fill: Some(b), text: Some(b) };
        Ok(())
    })
    .unwrap();
    assert_eq!(style(&mut s, a)["based_on"], json!(b));
    refused(&mut s, "style.set", json!({"id": b, "based_on": a}), "based on it");
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "style.apply", json!({"id": a, "ids": [shape], "page": 1}));
    run(&mut s, "style.delete", json!({"id": a}));
    assert_eq!(links(&s, shape), Links { line: Some(b), fill: Some(b), text: Some(b) });
    assert_ne!(style(&mut s, b)["based_on"], json!(a), "no style is based on one that is gone");
}

#[test]
fn a_deleted_style_leaves_the_masters_and_the_defaults_of_the_drawing() {
    let mut s = blank_session();
    let a = add(&mut s, json!({"name": "A"}));
    drop_shape(&mut s, "rectangle", 3.0, 3.0);
    s.edit("test: a master shape and the drawing's sheet with the style", |d| {
        let links = Links { line: Some(a), fill: Some(a), text: Some(a) };
        let master = Arc::make_mut(d.masters.get_mut(0).unwrap());
        let held = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        Arc::make_mut(&mut held.sheet).links = links;
        Arc::make_mut(&mut d.sheet).links = links;
        Ok(())
    })
    .unwrap();
    run(&mut s, "style.delete", json!({"id": a}));
    let d = doc(&s);
    let held = d.masters.iter().next().unwrap().shapes.iter().next().unwrap();
    assert_eq!(held.sheet.links, Links { line: Some(0), fill: Some(0), text: Some(0) });
    assert_eq!(d.sheet.links, Links { line: Some(0), fill: Some(0), text: Some(0) });
}

// ---- the file --------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_style_and_the_shape_that_has_it_go_through_vsdx_and_diacraft() {
    for name in ["a.vsdx", "a.diacraft"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let id = add(&mut s, json!({"name": "Kept", "includes_fill": false, "hidden": true}));
        let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
        run(&mut s, "style.apply", json!({"id": id, "ids": [shape], "page": 1}));
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": dir.path(name)}));
        let found = style(&mut t, id);
        assert_eq!((found["name"].clone(), found["fill"].clone(), found["hidden"].clone()), (json!("Kept"), json!(false), json!(true)), "{name}");
        assert_eq!(links(&t, shape).line, Some(id), "{name}");
    }
}
