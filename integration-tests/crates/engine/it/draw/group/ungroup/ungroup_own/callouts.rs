//! A callout of the Insert tab is one shape to a person, also where a design draws it with several: Ungroup refuses it in words, and it stays tied to its shape.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::of_master::refused;
use super::shape_of;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run};

/// The styles of the gallery whose callouts are groups, each with the callout made on a page with the rectangle it points at.
fn grouped_callouts() -> Vec<(String, Session, u32)> {
    let mut s = blank_session();
    let styles: Vec<Json> = run(&mut s, "callout.styles", json!({}))["styles"].as_array().unwrap().clone();
    let mut found = Vec::new();
    for style in &styles {
        let id = style["id"].as_str().unwrap().to_owned();
        let mut s = blank_session();
        let target = drop_shape(&mut s, "rectangle", 3.0, 3.0);
        let made = run(&mut s, "callout.insert", json!({"style": id, "ids": [target]}));
        let callout = u32::try_from(made["ids"][0].as_u64().unwrap()).unwrap();
        if shape_of(doc(&s), callout).has_members() {
            found.push((id, s, callout));
        }
    }
    found
}

#[test]
fn a_callout_that_is_a_group_is_refused_in_words_and_stays_whole() {
    let callouts = grouped_callouts();
    assert!(callouts.len() >= 10, "the designs of several paints: {}", callouts.len());
    for (style, mut s, callout) in callouts {
        for params in [json!({"ids": [callout]}), json!({"ids": [callout], "break_master": true})] {
            let says = refused(&mut s, "shape.ungroup", &params);
            assert!(says.contains("is a callout, so it was not ungrouped"), "{style}: {says}");
            assert!(!says.contains("lock"), "{style}: no lock keeps it: {says}");
        }
        assert_eq!(check_session(&s), Ok(()), "{style}");
    }
}

/// Beside a shape that can be taken apart the callout is passed over and named, as a group with `LockGroup` is.
#[test]
fn a_callout_beside_another_shape_is_passed_over_and_named() {
    let (style, mut s, callout) = grouped_callouts().swap_remove(0);
    let cube = drop_shape(&mut s, "cube", 8.0, 6.0);
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [callout, cube], "break_master": true}));
    assert_eq!((answer["ungrouped"].clone(), answer["locked"].clone()), (json!(1), json!([callout])), "{style}: {answer}");
    assert!(answer["says"].as_str().unwrap().contains("is a callout, so it was not ungrouped"), "{style}: {answer}");
    assert!(shape_of(doc(&s), callout).has_members(), "{style}: the callout is whole");
    assert!(!shape_of(doc(&s), cube).has_members(), "{style}: the cube is taken apart");
    assert_eq!(check_session(&s), Ok(()));
}

/// A callout inside a group goes with the others when that group is taken apart, and stays a callout.
#[test]
fn a_callout_inside_a_group_comes_out_of_it_whole() {
    let (style, mut s, callout) = grouped_callouts().swap_remove(0);
    let other = drop_shape(&mut s, "rectangle", 8.0, 6.0);
    let members = shape_of(doc(&s), callout).children.len();
    let made = run(&mut s, "shape.group", json!({"ids": [callout, other]}));
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [made["id"]]}));
    assert_eq!(answer["ungrouped"], json!(1), "{style}: {answer}");
    assert_eq!(shape_of(doc(&s), callout).children.len(), members, "{style}: the callout is whole");
    assert!(refused(&mut s, "shape.ungroup", &json!({"ids": [callout]})).contains("is a callout"), "{style}");
    assert_eq!(check_session(&s), Ok(()));
}
