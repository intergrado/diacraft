//! The modes of `select.by_type`, the role of callouts and the shapes on no layer (`{No Layer}`), the dialog.

use diacraft_doc::{Cell, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::select::{by_type, connector, guide, layers, on_layers, set_user};
use crate::draw::shapeops::shapeops::{error_of, ids, rect, session_with};
use crate::run;

/// 1 a plain shape, 2 a callout by its structure type, 3 a callout by its tie to 1, 4 a connector, 5 a container.
fn with_callouts() -> Session {
    let mut typed = rect(2, (3.0, 1.0, 4.0, 2.0)).build();
    set_user(&mut typed, "msvStructureType", "Callout");
    let tie = Cell::with_formula("SUM(DEPENDSON(6,Sheet.1!SheetRef()))", Some(Value::from_text("0")));
    let tied = rect(3, (5.0, 1.0, 6.0, 2.0)).cell("Relationships", tie).build();
    let mut container = rect(5, (5.0, 5.0, 6.0, 6.0)).build();
    set_user(&mut container, "msvStructureType", "Container");
    session_with(vec![rect(1, (1.0, 1.0, 2.0, 2.0)).build(), typed, tied, connector(4, (2.0, 1.5), (3.0, 1.5)), container])
}

/// 1 on Walls, 2 on Pipes, 3 on no layer, 4 listing a number the page has no layer for, 5 a guide on no layer.
fn layered() -> Session {
    let mut s = session_with(vec![
        on_layers(rect(1, (1.0, 1.0, 2.0, 2.0)), "0"),
        on_layers(rect(2, (3.0, 1.0, 4.0, 2.0)), "1"),
        rect(3, (5.0, 1.0, 6.0, 2.0)).build(),
        on_layers(rect(4, (7.0, 1.0, 8.0, 2.0)), "7"),
        guide(5),
    ]);
    layers(&mut s, &[]);
    s
}

#[test]
fn callouts_are_a_role_of_their_own() {
    let mut s = with_callouts();
    assert_eq!(by_type(&mut s, json!({"roles": ["callout"]})), [2, 3]);
    assert_eq!(by_type(&mut s, json!({"roles": ["connector"]})), [4]);
    assert_eq!(by_type(&mut s, json!({"roles": ["callout", "container"]})), [2, 3, 5]);
    // A callout is still a shape to the types, and the words take any case.
    assert_eq!(by_type(&mut s, json!({"roles": ["Callout"], "types": ["shape"]})), [2, 3]);
}

#[test]
fn no_layer_takes_the_shapes_on_none_of_the_layers_of_the_page() {
    let mut s = layered();
    assert_eq!(by_type(&mut s, json!({"no_layer": true})), [3, 4, 5]);
    assert_eq!(by_type(&mut s, json!({"layers": ["Walls"], "no_layer": true})), [1, 3, 4, 5]);
    assert_eq!(by_type(&mut s, json!({"types": ["shape"], "no_layer": true})), [3, 4]);
    let error = error_of(&mut s, "select.by_type", &json!({"no_layer": false}));
    assert!(error.to_string().contains("give types, roles or layers"), "{error}");
}

#[test]
fn on_a_page_with_no_layers_every_shape_is_on_no_layer() {
    let mut s = with_callouts();
    assert_eq!(by_type(&mut s, json!({"no_layer": true})), [1, 2, 3, 4, 5]);
}

#[test]
fn a_mode_reads_its_own_list_alone_and_an_empty_one_takes_nothing() {
    let mut s = with_callouts();
    assert_eq!(by_type(&mut s, json!({"mode": "role", "roles": ["connector"]})), [4]);
    assert_eq!(by_type(&mut s, json!({"mode": "type", "types": ["shape"]})), [1, 2, 3, 4, 5]);
    assert_eq!(by_type(&mut s, json!({"mode": "layer", "no_layer": true})), [1, 2, 3, 4, 5]);
    for params in
        [json!({"mode": "type", "types": []}), json!({"mode": "role", "roles": []}), json!({"mode": "layer", "layers": [], "no_layer": false})]
    {
        let answer = run(&mut s, "select.by_type", params.clone());
        assert_eq!(ids(&answer, "ids"), Vec::<u32>::new(), "{params}: {answer}");
        assert_eq!(answer["count"], 0, "{params}: {answer}");
    }
}

#[test]
fn a_mode_refuses_in_words_the_lists_of_another_mode_and_a_missing_one() {
    let mut s = with_callouts();
    let cases: [(Json, &str); 9] = [
        (json!({"mode": "colour"}), "no mode `colour`; the modes are type, role and layer"),
        (json!({"mode": 3}), "`mode` must be type, role or layer"),
        (json!({"mode": "type"}), "with mode `type` give `types`"),
        (json!({"mode": "role"}), "with mode `role` give `roles`"),
        (json!({"mode": "layer"}), "with mode `layer` give `layers` or `no_layer`"),
        (json!({"mode": "type", "types": ["shape"], "roles": ["connector"]}), "`roles` is read with mode `role`, not with mode `type`"),
        (json!({"mode": "role", "roles": [], "layers": ["Walls"]}), "`layers` is read with mode `layer`, not with mode `role`"),
        (json!({"mode": "type", "types": [], "no_layer": true}), "`no_layer` is read with mode `layer`, not with mode `type`"),
        (json!({"no_layer": "yes"}), "`no_layer` must be true or false"),
    ];
    for (params, words) in cases {
        let error = error_of(&mut s, "select.by_type", &params);
        assert!(error.to_string().contains(words), "{params}: {error}");
    }
}

/// The dialog's All ticks every layer of a page with many, so a list of them holds as many as a page has.
#[test]
fn a_list_of_layers_holds_as_many_as_a_page_has() {
    let mut s = session_with(vec![on_layers(rect(1, (1.0, 1.0, 2.0, 2.0)), "150")]);
    for n in 0..200 {
        run(&mut s, "layer.add", json!({"name": format!("L{n:03}")}));
    }
    let every: Vec<u32> = (0..200).collect();
    assert_eq!(by_type(&mut s, json!({"mode": "layer", "layers": every, "no_layer": true})), [1]);
}

#[test]
fn the_choices_count_the_callouts_and_the_shapes_on_no_layer() {
    let mut s = with_callouts();
    let answer = run(&mut s, "select.choices", json!({}));
    let roles: Vec<(&str, u64)> =
        answer["roles"].as_array().unwrap().iter().map(|t| (t["word"].as_str().unwrap(), t["count"].as_u64().unwrap())).collect();
    assert_eq!(roles, [("connector", 1), ("container", 1), ("callout", 2)]);
    assert_eq!(answer["roles"][2]["label"], "Callouts");
    assert_eq!(answer["no_layer"], 5, "a page with no layers: every shape");
    let mut s = layered();
    assert_eq!(run(&mut s, "select.choices", json!({}))["no_layer"], 3);
}

/// A background page is asked by its number as any page is.
#[test]
fn a_background_page_answers_for_its_own_shapes() {
    let mut s = with_callouts();
    let added = run(&mut s, "page.add", json!({"name": "Back", "background": true}));
    let page = added["id"].as_u64().unwrap();
    let dropped = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0}));
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    assert_eq!(by_type(&mut s, json!({"mode": "type", "types": ["shape"], "page": page})), [id]);
}
