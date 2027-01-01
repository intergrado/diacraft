//! The one pool a blank BPMN drawing starts with: where it stands in both unit systems, that it is the pool a drop makes, and that a drawing whose
//! stencil could not be had opens without it.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{Document, Owner, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::typing_target;
use diacraft_engine::stencil::store::{self, Provider, Why, with_provider};
use serde_json::json;

use crate::draw::container::container::{assert_box, boxed};
use crate::draw::container::lanes::swimlane::structure;
use crate::draw::shapes::edit::doc;
use crate::{check_session, run};

/// A new drawing from the built-in template `template` in `units`.
pub(crate) fn started(template: &str, units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": template, "units": units }));
    s
}

/// The `ID`s of the shapes of the first page, in the drawing order.
pub(crate) fn ids_in_order(d: &Document) -> Vec<u32> {
    d.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// The characters of the text where typing on the shape `id` of page 1 goes: its own, or the member's that typing on the group is sent to.
pub(crate) fn text_of(d: &Document, id: u32) -> String {
    let at = d.find_shape(Owner::Page(1), typing_target(d, 1, id)).unwrap();
    let text = d.shape(&at).and_then(|shape| shape.text.as_ref());
    text.map(|t| t.parts.iter().filter_map(|part| if let TextPart::Chars(c) = part { Some(&**c) } else { None }).collect()).unwrap_or_default()
}

/// How wide the strip of a pool's name is, left of its lanes, in inches: a dropped pool's.
pub(crate) fn strip() -> f64 {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "shape.drop", json!({ "master": "bpmn.pool", "page": 1, "x": 4.0, "y": 5.0 }));
    let [frame, _, lane] = ids_in_order(doc(&s))[..] else { panic!("a pool is a frame, a list and a lane") };
    boxed(doc(&s), lane).0 - boxed(doc(&s), frame).0
}

pub(crate) fn undo_steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

#[test]
fn a_blank_bpmn_drawing_starts_with_one_pool_of_one_lane_at_the_top_of_the_page() {
    for (units, (left, bottom, right, top)) in [("us", (0.3, 5.6, 10.7, 7.6)), ("metric", (0.654_331, 5.481_890, 11.054_331, 7.481_890))] {
        let mut s = started("bpmn_diagram", units);
        let found = run(&mut s, "swimlane.info", json!({}))["structures"].as_array().unwrap().clone();
        assert_eq!(found.len(), 1, "{units}: one structure of lanes");
        let ids = ids_in_order(doc(&s));
        assert_eq!(ids.len(), 3, "{units}: the frame, the list and the lane");
        assert_eq!((found[0]["frame"].as_u64(), found[0]["lanes"][0]["id"].as_u64()), (Some(u64::from(ids[0])), Some(u64::from(ids[2]))), "{units}");
        assert_eq!(found[0]["lanes"].as_array().unwrap().len(), 1, "{units}");
        assert_box(&format!("{units}: the frame"), boxed(doc(&s), ids[0]), (left, bottom, right, top));
        assert_box(&format!("{units}: the lane"), boxed(doc(&s), ids[2]), (left + strip(), bottom, right, top));
        assert_eq!((text_of(doc(&s), ids[0]), text_of(doc(&s), ids[2])), ("Pool".to_owned(), "Lane".to_owned()), "{units}");
        assert!(undo_steps(&s) == 0 && !s.is_dirty(), "{units}: no step to undo, and clean");
        assert_eq!(check_session(&s), Ok(()), "{units}");
    }
}

/// The pool is the structure a drop of the Pool master makes: but for their places and sizes, the shapes hold the same cells.
#[test]
fn the_pool_of_a_blank_bpmn_drawing_is_the_one_a_drop_makes() {
    let mut s = started("bpmn_diagram", "us");
    let first = ids_in_order(doc(&s));
    let dropped = run(&mut s, "shape.drop", json!({ "master": "bpmn.pool", "page": 1, "x": 5.0, "y": 2.0 }));
    assert_eq!(dropped["name"], "Pool");
    let second: Vec<u32> = ids_in_order(doc(&s)).into_iter().filter(|id| !first.contains(id)).collect();
    assert_eq!(second.len(), first.len());
    let names = |id: u32| {
        let at = doc(&s).find_shape(Owner::Page(1), id).unwrap();
        let shape = doc(&s).shape(&at).unwrap();
        let cells: BTreeSet<String> = shape.sheet.cells.keys().map(|name| name.as_str().to_owned()).collect();
        let sections: BTreeMap<String, usize> = shape.sheet.sections.iter().map(|s| (s.name.as_str().to_owned(), s.rows.len())).collect();
        (cells, sections, shape.sheet.links)
    };
    for (a, b) in first.iter().zip(&second) {
        assert_eq!(names(*a), names(*b), "shape {a} of the template against shape {b} of the drop");
    }
}

#[test]
fn a_lane_added_after_the_first_makes_the_blank_pool_grow_downward_inside_the_page() {
    let mut s = started("bpmn_diagram", "us");
    let lane = structure(&mut s)["lanes"][0]["id"].clone();
    run(&mut s, "swimlane.insert", json!({ "lane": lane }));
    let st = structure(&mut s);
    assert_eq!(st["lanes"].as_array().unwrap().len(), 2);
    let frame = u32::try_from(st["frame"].as_u64().unwrap()).unwrap();
    assert_box("the frame", boxed(doc(&s), frame), (0.3, 3.6, 10.7, 7.6));
    let setup = run(&mut s, "page.setup", json!({}));
    assert_eq!((setup["width"].as_f64(), setup["height"].as_f64()), (Some(11.0), Some(8.5)), "the page did not grow");
}

#[test]
fn a_blank_bpmn_drawing_whose_stencil_failed_opens_without_its_pool_and_says_so() {
    with_provider(&Provider::fetched(), || {
        store::fail("bpmn", Why::Server(404));
        let mut s = Session::isolated();
        let answer = run(&mut s, "file.new", json!({ "template": "bpmn_diagram", "units": "us" }));
        assert!(ids_in_order(doc(&s)).is_empty(), "no pool on the page");
        let said = answer["warnings"].to_string();
        assert!(said.contains("the shape `Pool` was not placed: BPMN Shapes could not be loaded: the server answered 404."), "{said}");
    });
}
