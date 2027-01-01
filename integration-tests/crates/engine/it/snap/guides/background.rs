//! Guides of a background page (`docs/commands/page.md`, "Guides"): they pull a shape on the page in front of them when Guides is ticked, and hold nothing there. Lengths are paper inches.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::snap::SnapPage;
use serde_json::{Value, json};

use crate::{blank_session, check_session, run};

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn value(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// How many rows hold shape `id` to guide `g` on the front page.
fn rows(s: &Session, id: u32, g: u32) -> usize {
    s.document().unwrap().page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id && c.to_sheet == g).count()
}

/// A session where only guides pull.
fn guides_only() -> Session {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    s
}

fn background_page(s: &mut Session) -> u32 {
    id_of(&run(s, "page.add", json!({"background": true})))
}

/// A background page that page 1 stands on.
fn background_of_the_front(s: &mut Session) -> u32 {
    let back = background_page(s);
    run(s, "page.background", json!({"page": 1, "background": back}));
    back
}

fn guide(s: &mut Session, page: u32, orientation: &str, at: f64) -> u32 {
    id_of(&run(s, "guide.add", json!({"page": page, "orientation": orientation, "at": at})))
}

fn rectangle(s: &mut Session, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": x, "y": y})))
}

#[test]
fn a_background_pages_guide_pulls_a_shape_and_holds_nothing() {
    let mut s = guides_only();
    let back = background_of_the_front(&mut s);
    let g = guide(&mut s, back, "vertical", 4.0);
    let r = rectangle(&mut s, 6.0, 5.0);
    let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.0, "snap": true}));
    assert!(near(value(&s, r, "PinX"), 4.0), "pulled onto the background guide by its middle: {answer}");
    assert!(answer["snap"]["hits"].as_array().is_some_and(|hits| hits.iter().any(|hit| hit["target"] == "guide")), "the hit is a guide: {answer}");
    assert_eq!((answer["snap"]["holds"].clone(), answer["snap"]["held"].clone(), rows(&s, r, g)), (json!([]), json!([]), 0), "{answer}");
    run(&mut s, "guide.move", json!({"page": back, "id": g, "at": 5.0}));
    assert!(near(value(&s, r, "PinX"), 4.0), "not held: it stays when the background guide moves");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn with_guides_clear_a_background_pages_guide_pulls_nothing() {
    let mut s = guides_only();
    let back = background_of_the_front(&mut s);
    let _g = guide(&mut s, back, "vertical", 4.0);
    run(&mut s, "snap.set", json!({"guides": false}));
    let r = rectangle(&mut s, 6.0, 5.0);
    let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.0, "snap": true}));
    assert!(near(value(&s, r, "PinX"), 4.03), "Guides clear leaves it where it was let go: {answer}");
}

#[test]
fn the_guide_of_the_background_of_a_background_pulls_a_shape() {
    let mut s = guides_only();
    let near_back = background_page(&mut s);
    let far_back = background_page(&mut s);
    run(&mut s, "page.background", json!({"page": near_back, "background": far_back}));
    run(&mut s, "page.background", json!({"page": 1, "background": near_back}));
    let _g = guide(&mut s, far_back, "vertical", 4.0);
    let r = rectangle(&mut s, 6.0, 5.0);
    let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.0, "snap": true}));
    assert!(near(value(&s, r, "PinX"), 4.0), "the far background's guide pulls through the chain: {answer}");
    assert_eq!((answer["snap"]["holds"].clone(), answer["snap"]["held"].clone()), (json!([]), json!([])), "{answer}");
}

#[test]
fn a_background_pages_guide_point_pulls_a_shape_and_holds_nothing() {
    let mut s = guides_only();
    let back = background_of_the_front(&mut s);
    let p = id_of(&run(&mut s, "guide.add", json!({"page": back, "x": 4.0, "y": 5.0})));
    let r = rectangle(&mut s, 6.0, 5.0);
    let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.03, "snap": true}));
    assert!(near(value(&s, r, "PinX"), 4.0) && near(value(&s, r, "PinY"), 5.0), "pulled to the background point: {answer}");
    assert_eq!((answer["snap"]["holds"].clone(), answer["snap"]["held"].clone(), rows(&s, r, p)), (json!([]), json!([]), 0), "{answer}");
}

#[test]
fn a_background_pages_guide_at_another_drawing_scale_is_read_in_paper_inches() {
    let mut s = guides_only();
    let back = background_of_the_front(&mut s);
    run(&mut s, "page.scale", json!({"page": back, "paper": 1.0, "drawing": 2.0}));
    let _g = guide(&mut s, back, "vertical", 4.0);
    let r = rectangle(&mut s, 6.0, 5.0);
    let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.0, "snap": true}));
    assert!(near(value(&s, r, "PinX"), 4.0), "the guide is at 4 paper inches of the background's scale: {answer}");
}

#[test]
fn a_page_that_is_its_own_background_ends_and_reads_its_own_guide_once() {
    let mut s = blank_session();
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 4.0}));
    let mut doc = s.document().unwrap().clone();
    {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let id = page.id;
        page.back_page = Some(id);
    }
    let s = Session::with_test_document(doc).unwrap();
    let read = SnapPage::read(s.document().unwrap(), 1).unwrap();
    assert_eq!(read.guides.len(), 1, "its own guide is read once and the chain ends: {:?}", read.guides);
    assert!(near(read.guides[0].at, 4.0), "{:?}", read.guides);
}

#[test]
fn shapes_of_a_background_page_do_not_pull_a_shape_on_the_front_page() {
    let mut s = guides_only();
    let back = background_of_the_front(&mut s);
    let _behind = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": back, "x": 4.0, "y": 5.0})));
    let r = rectangle(&mut s, 6.0, 5.0);
    let answer = run(&mut s, "shape.move", json!({"ids": [r], "dx": -1.97, "dy": 0.0, "snap": true}));
    assert!(near(value(&s, r, "PinX"), 4.03), "shapes of a background page do not pull: {answer}");
}
