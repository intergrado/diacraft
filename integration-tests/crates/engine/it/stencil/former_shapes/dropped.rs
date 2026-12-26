//! Shapes of today whose masters are given a former identity, in the places of the engine that ask what a shape on a page is and that the drawing of `saved` does not reach.

use diacraft_doc::CellAddr;
use diacraft_engine::Session;
use diacraft_engine::test_support::former_identities;
use serde_json::json;

use super::{base_id_of, near, number, own_formula, renew_masters, row_number};
use crate::io::formats::drawiofile::drawio_library::{file_of, lab, opened, saved};
use crate::run;

/// A new metric drawing.
fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({"page": 1, "master": master, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{master}: {answer}"))).unwrap()
}

/// The left end of the second duct is moved onto the right end of the first: 0.59055 in is the length of each.
#[test]
fn an_old_duct_moved_to_the_end_of_another_joins_it() {
    let mut s = drawing();
    let first = drop_at(&mut s, "hvac-ductwork.straight-duct", 3.0, 5.0);
    let second = drop_at(&mut s, "hvac-ductwork.straight-duct", 6.0, 7.0);
    let _told = renew_masters(&mut s);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [second], "dx": 0.590_551_181_102_362_3 - 3.0, "dy": -2.0}));
    let pin = own_formula(&s, 1, second, &CellAddr::direct("PinX"));
    assert!(pin.contains(&format!("Sheet.{first}!")), "the second duct is held at the end of the first: {pin}");
}

/// Add a Dimension drops the Controller dimension of the wall's own stencil.
#[test]
fn a_dimension_added_to_an_old_wall_is_the_one_of_the_walls_stencil() {
    let mut s = drawing();
    let wall = drop_at(&mut s, "walls-doors-windows.wall", 4.0, 5.0);
    let _told = renew_masters(&mut s);
    assert_eq!(run(&mut s, "shape.run_action", json!({"page": 1, "id": wall, "row": "AddaDimension"}))["changed"], true);
    let ids: Vec<u32> = s.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| *id != wall).collect();
    let [added] = ids.as_slice() else { panic!("one shape is added to the wall: {ids:?}") };
    assert_eq!(former_identities::known(&base_id_of(&s, 1, *added)), Some("walls-doors-windows.controller-dimension"));
}

#[test]
fn an_old_topic_takes_its_next_outline() {
    let mut s = drawing();
    let topic = drop_at(&mut s, "brainstorming.topic", 4.0, 5.0);
    let was = row_number(&s, 1, topic, "User", "shapelook");
    let _told = renew_masters(&mut s);
    assert_eq!(run(&mut s, "shape.run_action", json!({"page": 1, "id": topic, "row": "Row_4"}))["changed"], true);
    let is = row_number(&s, 1, topic, "User", "shapelook");
    assert!((is - was).abs() > 0.5, "the outline {was} is another now: {is}");
}

/// The grip moves along the border and makes it thicker or thinner, as the border's own law says; the generic drag would leave its height.
#[test]
fn the_length_grip_of_an_old_silt_chain_follows_the_borders_law() {
    let mut s = drawing();
    let chain = drop_at(&mut s, "embellishments.silt-chain", 4.0, 5.0);
    let _told = renew_masters(&mut s);
    let was = number(&s, 1, chain, "Height");
    let answer = run(&mut s, "shape.move_control", json!({"page": 1, "id": chain, "row": "Length", "dx": 0.2, "dy": 0.0}));
    assert_eq!(answer["law"], "embellishments.silt-chain", "{answer}");
    near(number(&s, 1, chain, "Height"), was + 0.2, "the border's thickness");
}

/// A library shape of draw.io's that is drawn as one of the built-in masters is written by its name, and not by its outline.
#[test]
fn a_library_shape_drawn_as_an_old_master_is_saved_by_its_name() {
    let (mut s, _dir, _) = opened("star.drawio", &file_of(&lab("s", "shape=mxgraph.basic.star;", "", 100.0, 100.0, 100.0, 100.0)));
    let by_name = "shape=mxgraph.basic.star";
    assert!(saved(s.document().unwrap()).contains(by_name), "with the master as it is written now");
    let _told = renew_masters(&mut s);
    let xml = saved(s.document().unwrap());
    assert!(xml.contains(by_name), "{xml}");
}
