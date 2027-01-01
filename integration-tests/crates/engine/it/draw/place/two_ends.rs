//! Shapes with two ends that have a height of their own, and the ends and length of several lines at once,
//! through `Session::execute` as the control channel calls it. Lengths are paper inches on a page at 1:1.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::panels::{assert_unchanged, error_of};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, run, snapshot};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The ends of line `id` on the page: begin x and y, end x and y.
fn ends(s: &mut Session, id: u32) -> [f64; 4] {
    let place = run(s, "shape.placement", json!({"ids": [id], "page": 1}))["shapes"][0].clone();
    let at = |end: &str, axis: &str| place[end][axis].as_f64().unwrap_or_else(|| panic!("no {end} {axis} in {place}"));
    [at("begin", "x"), at("begin", "y"), at("end", "x"), at("end", "y")]
}

fn assert_ends(s: &mut Session, id: u32, want: [f64; 4], what: &str) {
    let got = ends(s, id);
    assert!(got.iter().zip(&want).all(|(a, b)| near(*a, *b)), "{what}: shape {id} has its ends at {got:?}, not at {want:?}");
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn last_step(s: &Session) -> Option<String> {
    s.history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// A free connector between two places of the page, which is a line with two ends and no height.
fn connector(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}, "page": 1})))
}

fn size(s: &mut Session, ids: &[u32], height: f64) -> Json {
    run(s, "shape.size", json!({"ids": ids, "height": height, "page": 1}))
}

#[test]
fn a_block_arrow_takes_a_height_with_both_ends_where_they_were_in_one_step() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "arrows.block-single", 4.0, 4.0);
    let (was, height, before) = (ends(&mut s, a), num(doc(&s), a, "Height"), steps(&s));
    assert_eq!(size(&mut s, &[a], 0.75)["sized"], 1);
    assert!(near(num(doc(&s), a, "Height"), 0.75), "{}", num(doc(&s), a, "Height"));
    assert_ends(&mut s, a, was, "a new height");
    assert_eq!((steps(&s), last_step(&s).as_deref()), (before + 1, Some("Size & Position 1-D")));
    run(&mut s, "edit.undo", json!({}));
    assert!(near(num(doc(&s), a, "Height"), height), "one Undo takes it back");
}

#[test]
fn a_wall_takes_a_height_and_the_door_in_it_takes_the_new_thickness() {
    let mut s = blank_session();
    let wall = drop_shape(&mut s, "walls-doors-windows.wall", 4.0, 4.0);
    let door = drop_shape(&mut s, "walls-doors-windows.door", 4.0, 4.0);
    let was = ends(&mut s, wall);
    assert_eq!(size(&mut s, &[wall], 0.3)["sized"], 1);
    let d = doc(&s);
    assert!(near(num(d, wall, "Height"), 0.3) && near(num(d, door, "Height"), 0.3), "{} {}", num(d, wall, "Height"), num(d, door, "Height"));
    assert_ends(&mut s, wall, was, "a thicker wall");
}

#[test]
fn a_group_with_two_ends_takes_a_height_and_its_members_follow() {
    let mut s = blank_session();
    let group = drop_shape(&mut s, "blocks.1d-single", 4.0, 4.0);
    let was = ends(&mut s, group);
    assert_eq!(size(&mut s, &[group], 1.5)["sized"], 1);
    let d = doc(&s);
    assert!(near(num(d, group, "Height"), 1.5), "{}", num(d, group, "Height"));
    let members: Vec<u32> = d.shape(&d.find_shape(Owner::Page(1), group).unwrap()).unwrap().children.iter().map(|c| c.id).collect();
    assert!(!members.is_empty() && members.iter().all(|id| near(num(d, *id, "Height"), 1.5)), "the members are as high as the group");
    assert_ends(&mut s, group, was, "a higher group");
}

#[test]
fn a_height_that_a_formula_holds_or_a_lock_keeps_is_refused_in_words_and_changes_nothing() {
    let mut s = blank_session();
    let road = drop_shape(&mut s, "road-shapes.road-round", 3.0, 3.0);
    let dimension = drop_shape(&mut s, "dimensioning-engineering.horizontal", 6.0, 3.0);
    let locked = drop_shape(&mut s, "arrows.block-single", 3.0, 6.0);
    run(&mut s, "sheet.set_cell", json!({"id": locked, "cell": "LockHeight", "formula": "1", "page": 1}));
    let guarded = drop_shape(&mut s, "arrows.block-single", 6.0, 6.0);
    run(&mut s, "sheet.set_cell", json!({"id": guarded, "cell": "Height", "formula": "GUARD(0.5 in)", "page": 1}));
    let held = "locked against changes to its height";
    for id in [dimension, locked] {
        let before = snapshot(&s);
        let e = error_of(&mut s, "shape.size", &json!({"ids": [id], "height": 1.0, "page": 1}));
        assert!(e.to_string().contains(held), "shape {id}: {e}");
        assert_unchanged(&s, &before, held);
    }
    // A guard, the shape's own or its master's, holds the height and says nothing: it is listed under `guarded`.
    for id in [road, guarded] {
        let before = snapshot(&s);
        let r = size(&mut s, &[id], 1.0);
        assert_eq!((&r["sized"], &r["guarded"]), (&json!(0), &json!([{"id": id, "cells": ["Height"]}])), "shape {id}: {r}");
        assert_unchanged(&s, &before, "a guard");
    }
}

#[test]
fn a_connector_and_a_straight_line_have_no_height_to_change() {
    let mut s = blank_session();
    let joined = connector(&mut s, (1.0, 1.0), (3.0, 1.0));
    let line = drop_shape(&mut s, "arrows.straight-line", 4.0, 4.0);
    let curtain = drop_shape(&mut s, "walls-shell-structure.curtain-wall", 4.0, 6.0);
    for id in [joined, line, curtain] {
        let before = snapshot(&s);
        let e = error_of(&mut s, "shape.size", &json!({"ids": [id], "height": 1.0, "page": 1}));
        assert!(e.to_string().contains("it is sized by its ends"), "shape {id}: {e}");
        assert_unchanged(&s, &before, "no height");
    }
}

#[test]
fn several_lines_take_one_height_each_about_its_own_ends_in_one_step() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "arrows.block-single", 3.0, 3.0);
    let b = drop_shape(&mut s, "arrows.block-double", 3.0, 5.0);
    let c = connector(&mut s, (1.0, 1.0), (3.0, 1.0));
    let (was_a, was_b, before) = (ends(&mut s, a), ends(&mut s, b), steps(&s));
    let r = size(&mut s, &[a, b, c], 0.8);
    assert_eq!(r["sized"], 2, "{r}");
    assert!(r["says"].as_str().is_some_and(|w| w.contains("sized by its ends")), "the connector is told of: {r}");
    let d = doc(&s);
    assert!(near(num(d, a, "Height"), 0.8) && near(num(d, b, "Height"), 0.8));
    assert_ends(&mut s, a, was_a, "the first");
    assert_ends(&mut s, b, was_b, "the second");
    assert_eq!((steps(&s), last_step(&s).as_deref()), (before + 1, Some("Size & Position 1-D")));
}

#[test]
fn a_length_given_to_several_lines_goes_to_each_about_its_begin_in_one_step() {
    let mut s = blank_session();
    let a = connector(&mut s, (1.0, 1.0), (3.0, 1.0));
    let b = connector(&mut s, (1.0, 2.0), (1.0, 5.0));
    let before = steps(&s);
    let r = run(&mut s, "shape.set_length", json!({"ids": [a, b], "length": 4.0, "page": 1}));
    assert_eq!(r["changed"], 2, "{r}");
    assert_ends(&mut s, a, [1.0, 1.0, 5.0, 1.0], "the level line");
    assert_ends(&mut s, b, [1.0, 2.0, 1.0, 6.0], "the upright line");
    assert_eq!((steps(&s), last_step(&s).as_deref()), (before + 1, Some("Size & Position 1-D")));
    run(&mut s, "edit.undo", json!({}));
    assert_ends(&mut s, a, [1.0, 1.0, 3.0, 1.0], "one Undo");
    assert_ends(&mut s, b, [1.0, 2.0, 1.0, 5.0], "one Undo");
}

#[test]
fn a_place_given_to_several_lines_moves_the_end_of_each_and_a_line_that_is_glued_there_is_passed_over() {
    let mut s = blank_session();
    let box_a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let box_b = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    let held = id_of(&run(&mut s, "connector.add", json!({"from": {"id": box_a}, "to": {"id": box_b}, "page": 1})));
    let a = connector(&mut s, (1.0, 4.0), (3.0, 4.0));
    let b = connector(&mut s, (1.0, 6.0), (3.0, 6.0));
    let held_was = ends(&mut s, held);
    let before = steps(&s);
    let r = run(&mut s, "shape.set_end", json!({"ids": [a, held, b], "end": "begin", "x": 0.5, "page": 1}));
    assert_eq!(r["changed"], 2, "{r}");
    assert!(r["says"].as_str().is_some_and(|w| w.contains("glued")), "the glued line is told of: {r}");
    assert_ends(&mut s, a, [0.5, 4.0, 3.0, 4.0], "the first");
    assert_ends(&mut s, b, [0.5, 6.0, 3.0, 6.0], "the second");
    assert_ends(&mut s, held, held_was, "the glued one stays");
    assert_eq!((steps(&s), last_step(&s).as_deref()), (before + 1, Some("Size & Position 1-D")));
    // A call that moves none for the glue fails in its words, and makes no step.
    let still = snapshot(&s);
    let e = error_of(&mut s, "shape.set_end", &json!({"ids": [held], "end": "begin", "x": 0.5, "page": 1}));
    assert!(e.to_string().contains("glued"), "{e}");
    assert_unchanged(&s, &still, "all glued");
}

#[test]
fn a_new_height_is_kept_by_a_vsdx_an_odg_and_a_diacraft_file() {
    for name in ["arrows.vsdx", "arrows.odg", "arrows.diacraft"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let arrow = drop_shape(&mut s, "arrows.block-single", 4.0, 4.0);
        let wall = drop_shape(&mut s, "walls-doors-windows.wall", 4.0, 2.0);
        assert_eq!(size(&mut s, &[arrow], 0.75)["sized"], 1);
        assert_eq!(size(&mut s, &[wall], 0.3)["sized"], 1);
        let (arrow_ends, wall_ends) = (ends(&mut s, arrow), ends(&mut s, wall));
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut again = blank_session();
        run(&mut again, "file.open", json!({"path": dir.path(name)}));
        let ids: Vec<u32> = doc(&again).pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
        assert_eq!(ids.len(), 2, "{name}: {ids:?}");
        for (id, height, was) in [(ids[0], 0.75, arrow_ends), (ids[1], 0.3, wall_ends)] {
            assert!(near(num(doc(&again), id, "Height"), height), "{name}: shape {id} is {} high", num(doc(&again), id, "Height"));
            assert_ends(&mut again, id, was, name);
        }
    }
}
