//! A connection point that glue made goes in the step in which its last end leaves; every other point stays.

use serde_json::json;

use super::{cell, connect, drawn, formula, give_point, glued, own_rows, point_glue, points, user};
use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

#[test]
fn a_point_that_glue_made_goes_with_the_last_connector_on_it() {
    let (mut s, shape) = drawn();
    let point = give_point(&mut s, shape, (0.25, 1.0), true);
    let first = connect(&mut s, 1.0, json!({"id": shape, "point": point}));
    let second = connect(&mut s, 5.0, json!({"id": shape, "point": point}));

    run(&mut s, "shape.delete", json!({"ids": [first]}));
    assert_eq!(points(s.document().unwrap(), shape).len(), 1, "the second connector still holds the point");
    assert_eq!(glued(s.document().unwrap(), second, "End"), Some((shape, 0)));

    let before = snapshot(&s);
    run(&mut s, "shape.delete", json!({"ids": [second]}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0), "the point goes and the section stays, with no row");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "in the step of the delete");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo gives the connector, its glue and the point back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
    check_session(&s).unwrap();
}

#[test]
fn both_connectors_deleted_at_once_take_the_point_with_them() {
    let (mut s, shape) = drawn();
    let point = give_point(&mut s, shape, (0.25, 1.0), true);
    let ids = [1.0, 5.0].map(|x| connect(&mut s, x, json!({"id": shape, "point": point})));
    run(&mut s, "shape.delete", json!({"ids": ids}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
}

#[test]
fn every_way_an_end_leaves_takes_the_point() {
    for way in ["free", "whole", "cut", "other"] {
        let (mut s, shape) = drawn();
        let point = give_point(&mut s, shape, (0.25, 1.0), true);
        let line = connect(&mut s, 1.0, json!({"id": shape, "point": point}));
        match way {
            "free" => run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"x": 6.0, "y": 7.0}})),
            "whole" => run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": shape}})),
            "cut" => run(&mut s, "edit.cut", json!({"ids": [line]})),
            _ => {
                let to = drop_shape(&mut s, "legacy.rectangle", 7.0, 3.0);
                run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"id": to, "point": 0}}))
            }
        };
        assert_eq!(own_rows(s.document().unwrap(), shape), Some(0), "{way}: the point goes with its last end");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_point_that_a_person_made_stays() {
    let (mut s, shape) = drawn();
    let point = give_point(&mut s, shape, (0.25, 1.0), false);
    let line = connect(&mut s, 1.0, json!({"id": shape, "point": point}));
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(points(s.document().unwrap(), shape), [("Width*0.25".to_owned(), "Height*1".to_owned(), 0.0, -1.0)]);
}

#[test]
fn a_point_that_glue_made_and_nothing_holds_stays_through_edits_that_take_no_end_off_it() {
    let (mut s, shape) = drawn();
    give_point(&mut s, shape, (0.25, 1.0), true);
    let other = drop_shape(&mut s, "legacy.rectangle", 7.0, 3.0);
    let line = connect(&mut s, 1.0, json!({"id": other, "point": 0}));
    run(&mut s, "shape.move", json!({"ids": [shape], "dx": 1.0, "dy": 0.0}));
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(points(s.document().unwrap(), shape).len(), 1);
}

#[test]
fn the_points_of_a_master_stay_and_the_one_that_glue_added_goes() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "legacy.rectangle", 3.0, 5.0);
    let of_master = points(s.document().unwrap(), shape);
    let point = give_point(&mut s, shape, (0.25, 1.0), true);
    let lines = [connect(&mut s, 1.0, json!({"id": shape, "point": point})), connect(&mut s, 5.0, json!({"id": shape, "point": 0}))];
    run(&mut s, "shape.delete", json!({"ids": lines}));
    assert_eq!(points(s.document().unwrap(), shape), of_master);
}

#[test]
fn the_points_after_it_close_up_and_what_names_them_follows() {
    let (mut s, shape) = drawn();
    let (made, own) = (give_point(&mut s, shape, (0.25, 1.0), true), give_point(&mut s, shape, (0.75, 1.0), false));
    let (going, staying) = (connect(&mut s, 1.0, json!({"id": shape, "point": made})), connect(&mut s, 5.0, json!({"id": shape, "point": own})));
    let reader = drop_shape(&mut s, "legacy.rectangle", 7.0, 3.0);
    run(&mut s, "sheet.add_section", json!({"id": reader, "page": 1, "section": "User-defined Cells"}));
    let named = "User.Row_1";
    run(&mut s, "sheet.set_cell", json!({"id": reader, "page": 1, "cell": named, "formula": format!("=Sheet.{shape}!Connections.X2")}));

    run(&mut s, "shape.delete", json!({"ids": [going]}));
    let d = s.document().unwrap();
    assert_eq!(points(d, shape), [("Width*0.75".to_owned(), "Height*1".to_owned(), 0.0, -1.0)]);
    assert_eq!(glued(d, staying, "End"), Some((shape, 0)), "the end that stays is glued to the same point by its new number");
    assert_eq!(formula(d, staying, &cell("EndX")), point_glue(shape, 1));
    assert_eq!(formula(d, reader, &user("Row_1")), Some(format!("Sheet.{shape}!Connections.X1")));
    check_session(&s).unwrap();
}

#[test]
fn a_point_that_a_formula_names_stays() {
    let (mut s, shape) = drawn();
    let point = give_point(&mut s, shape, (0.25, 1.0), true);
    let line = connect(&mut s, 1.0, json!({"id": shape, "point": point}));
    let reader = drop_shape(&mut s, "legacy.rectangle", 7.0, 3.0);
    run(&mut s, "sheet.add_section", json!({"id": reader, "page": 1, "section": "User-defined Cells"}));
    run(&mut s, "sheet.set_cell", json!({"id": reader, "page": 1, "cell": "User.Row_1", "formula": format!("=Sheet.{shape}!Connections.X1")}));
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    let d = s.document().unwrap();
    assert_eq!(own_rows(d, shape), Some(1), "no formula of a person is left without what it names");
    assert_eq!(formula(d, reader, &user("Row_1")), Some(format!("Sheet.{shape}!Connections.X1")));
}

#[test]
fn a_member_of_a_group_loses_its_point_too() {
    let (mut s, shape) = drawn();
    let other = drop_shape(&mut s, "legacy.rectangle", 7.0, 3.0);
    let point = give_point(&mut s, shape, (0.25, 1.0), true);
    run(&mut s, "shape.group", json!({"ids": [shape, other]}));
    let line = connect(&mut s, 1.0, json!({"id": shape, "point": point}));
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
}

#[test]
fn a_batch_that_lets_an_end_go_and_glues_it_again_keeps_one_step() {
    let (mut s, shape) = drawn();
    let point = give_point(&mut s, shape, (0.25, 1.0), true);
    let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"id": shape, "point": point}})));
    let before = snapshot(&s);
    run(
        &mut s,
        "command.batch",
        json!({"label": "Two ends", "commands": [
            {"command": "connector.reconnect", "params": {"id": line, "end": "end", "target": {"x": 6.0, "y": 7.0}}},
            {"command": "connector.reconnect", "params": {"id": line, "end": "end", "target": {"id": shape}}},
        ]}),
    );
    assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}
