//! The width of a wide arrow: its handle, the Size & Position window's commands, and the key a save writes.

use serde_json::json;

use super::{ARROW, assert_follows, assert_the_evaluators, between};
use crate::io::formats::drawiofile::drawio_edge_glue::{doc, edge, near, opened, way};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, save};
use crate::{run, snapshot};

#[test]
fn a_height_typed_for_an_arrow_is_its_width_and_is_saved() {
    let (mut s, _dir) = opened(&between(ARROW));
    let place = run(&mut s, "shape.placement", json!({"ids": [3]}));
    near((place["shapes"][0]["across"].as_f64().expect("a width"), 0.0), (0.2, 0.0), 1e-9, "20 px");
    let before = snapshot(&s);
    let done = run(&mut s, "shape.size", json!({"ids": [3], "height": 0.44}));
    assert_eq!(done["sized"], 1);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    assert_follows(doc(&s), 3, 44.0, "wider");
    assert_the_evaluators(doc(&s), "wider");
    let (xml, _) = save(doc(&s));
    assert_eq!(key_of(&xml, "s3", "width").as_deref(), Some("44"));
    assert_eq!(run(&mut s, "shape.size", json!({"ids": [3], "height": 0.44}))["sized"], 0, "it has that width");
}

#[test]
fn an_arrow_has_no_width_along_its_way_and_a_line_none_at_all() {
    let cells = format!(
        "{}{}",
        between(ARROW),
        edge("f", "", "", "", "<mxPoint x=\"100\" y=\"500\" as=\"sourcePoint\"/><mxPoint x=\"400\" y=\"500\" as=\"targetPoint\"/>")
    );
    let (mut s, _dir) = opened(&cells);
    for (id, size) in
        [(3, json!({"ids": [3], "width": 2.0})), (3, json!({"ids": [3], "width": 2.0, "height": 1.0})), (4, json!({"ids": [4], "height": 1.0}))]
    {
        let words = s.execute("shape.size", &size).expect_err("a refusal").to_string();
        assert!(words.contains(&format!("shape {id} is a line or a connector: it is sized by its ends")), "{words}");
    }
    let place = run(&mut s, "shape.placement", json!({"ids": [4]}));
    assert!(place["shapes"][0].get("across").is_none(), "{place}");
}

#[test]
fn the_handle_of_the_width_goes_where_it_is_dragged_and_both_sides_follow() {
    let (mut s, _dir) = opened(&between(ARROW));
    let handles = run(&mut s, "shape.controls", json!({"id": 3}));
    let handle = &handles["handles"][0];
    let at = |handle: &serde_json::Value| (handle["x"].as_f64().expect("x") * 100.0, (11.0 - handle["y"].as_f64().expect("y")) * 100.0);
    near(at(handle), (275.0, 115.0), 1e-3, "a quarter along the arrow, on its upper side");
    // Up by 15 px and along by 40, which changes nothing.
    let moved = run(&mut s, "shape.move_control", json!({"id": 3, "row": 0, "dx": 0.4, "dy": 0.15}));
    assert_eq!(moved["changed"], true, "{moved}");
    assert_follows(doc(&s), 3, 50.0, "15 px more at each side");
    let handles = run(&mut s, "shape.controls", json!({"id": 3}));
    near(at(&handles["handles"][0]), (275.0, 100.0), 1e-3, "the handle is on the side again");
    // Through the route to the other side.
    run(&mut s, "shape.move_control", json!({"id": 3, "row": 0, "dx": 0.0, "dy": -0.37}));
    assert_follows(doc(&s), 3, 24.0, "as far from the route on the other side");
    assert_eq!(key_of(&save(doc(&s)).0, "s3", "width").as_deref(), Some("24"));
}

#[test]
fn the_handle_of_a_bent_arrow_is_on_its_first_leg() {
    let cells = edge(
        "e",
        "shape=flexArrow;rounded=0;endArrow=classic;width=20;",
        "",
        "",
        &format!("<mxPoint x=\"100\" y=\"500\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/>{}", way(&[(100.0, 100.0)])),
    );
    let (mut s, _dir) = opened(&cells);
    let handles = run(&mut s, "shape.controls", json!({"id": 1}));
    let (x, y) = (handles["handles"][0]["x"].as_f64().expect("x") * 100.0, (11.0 - handles["handles"][0]["y"].as_f64().expect("y")) * 100.0);
    near((x, y), (90.0, 400.0), 1e-3, "left of the leg that climbs");
    run(&mut s, "shape.move_control", json!({"id": 1, "row": 0, "dx": -0.1, "dy": 0.0}));
    assert_follows(doc(&s), 1, 40.0, "10 px more at each side");
}
