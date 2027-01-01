//! The outline of a wide arrow follows its connector: a shape that moves, ends glued to points, a route set by hand, ends that are reversed.

use serde_json::json;

use super::{ARROW, assert_follows, assert_the_evaluators, between, outline, wanted};
use crate::io::formats::drawiofile::drawio_edge_glue::{connects_of, doc, drawn, edge, near, number, opened, vtx, way};
use crate::{run, snapshot};

#[test]
fn an_arrow_glued_to_two_shapes_opens_with_its_outline_along_its_route() {
    let (s, _dir) = opened(&between(ARROW));
    assert_eq!(drawn(doc(&s), 3).len(), 2, "one level leg");
    assert_follows(doc(&s), 3, 20.0, "as opened");
    assert_eq!(connects_of(doc(&s), 3).len(), 2, "a connector still, glued at both ends");
    assert_the_evaluators(doc(&s), "as opened");
}

#[test]
fn a_shape_that_moves_takes_the_arrow_along_with_as_many_bends_as_its_new_route_has() {
    let (mut s, _dir) = opened(&between(ARROW));
    let before = snapshot(&s);
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.0, "dy": -3.0}));
    assert!(drawn(doc(&s), 3).len() > 2, "the route bends: {:?}", drawn(doc(&s), 3));
    assert_follows(doc(&s), 3, 20.0, "with bends");
    assert_the_evaluators(doc(&s), "with bends");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one undo step");
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.0, "dy": 3.0}));
    assert_eq!(drawn(doc(&s), 3).len(), 2, "straight again");
    assert_follows(doc(&s), 3, 20.0, "straight again");
    run(&mut s, "edit.undo", json!({}));
    assert_follows(doc(&s), 3, 20.0, "undone");
}

#[test]
fn an_arrow_glued_to_points_and_one_with_waypoints_follow_too() {
    let points = format!("{ARROW}exitX=1;exitY=0.5;entryX=0.5;entryY=1;");
    let through = format!("{}{}{}", vtx("a", 100.0, 100.0), vtx("b", 500.0, 400.0), edge("e", ARROW, "a", "b", &way(&[(350.0, 250.0)])));
    let straight = "shape=flexArrow;rounded=0;endArrow=classic;width=20;";
    let slanted =
        format!("{}{}{}", vtx("a", 100.0, 100.0), vtx("b", 500.0, 400.0), edge("e", straight, "a", "b", &way(&[(300.0, 150.0), (350.0, 320.0)])));
    for cells in [between(&points), through, slanted] {
        let (mut s, _dir) = opened(&cells);
        assert_follows(doc(&s), 3, 20.0, "as opened");
        run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.7, "dy": -1.3}));
        assert_follows(doc(&s), 3, 20.0, "after a move");
        run(&mut s, "connector.reset", json!({"ids": [3]}));
        assert_follows(doc(&s), 3, 20.0, "routed again");
        assert_the_evaluators(doc(&s), "routed again");
    }
}

#[test]
fn the_head_stays_at_the_end_when_the_ends_are_reversed() {
    let cells = format!("{}{}{}", vtx("a", 100.0, 100.0), vtx("b", 500.0, 400.0), edge("e", ARROW, "a", "b", ""));
    let (mut s, _dir) = opened(&cells);
    let begin = drawn(doc(&s), 3)[0];
    run(&mut s, "connector.reverse_ends", json!({"ids": [3]}));
    near(*drawn(doc(&s), 3).last().unwrap(), begin, 1e-3, "the end is where the begin was");
    assert_follows(doc(&s), 3, 20.0, "reversed");
    assert_the_evaluators(doc(&s), "reversed");
}

#[test]
fn taking_the_arrow_off_an_end_takes_its_head_away_and_a_heavier_line_widens_the_body() {
    let (mut s, _dir) = opened(&between(ARROW));
    run(&mut s, "sheet.set_cell", json!({"id": 3, "page": 1, "cell": "EndArrow", "formula": "0"}));
    let flat = outline(doc(&s), 3);
    let tip = flat[5];
    near(flat[4], (tip.0, tip.1 - 10.0), 1e-3, "a flat end");
    run(&mut s, "sheet.set_cell", json!({"id": 3, "page": 1, "cell": "LineWeight", "formula": "0.04 in"}));
    near(outline(doc(&s), 3)[1], (202.0, 113.5), 1e-3, "20 px and 3 more, 2 px from the end");
    assert_the_evaluators(doc(&s), "by formulas alone");
}

#[test]
fn an_arrow_in_a_group_that_is_resized_keeps_its_outline_on_its_route() {
    let inside = format!(
        "{}{}",
        vtx("a", 100.0, 100.0),
        edge(
            "e",
            "shape=flexArrow;rounded=0;endArrow=classic;width=20;",
            "",
            "",
            "<mxPoint x=\"100\" y=\"300\" as=\"sourcePoint\"/><mxPoint x=\"400\" y=\"300\" as=\"targetPoint\"/>"
        )
    );
    let (mut s, _dir) = opened(&inside);
    let ids: Vec<u32> = vec![1, 2];
    let group = run(&mut s, "shape.group", json!({"ids": ids}))["id"].as_u64().expect("a group");
    run(&mut s, "shape.size", json!({"ids": [group], "width": 5.0, "height": 4.0}));
    let ungrouped = run(&mut s, "shape.ungroup", json!({"ids": [group]}));
    assert!(!ungrouped.is_null());
    let route = drawn(doc(&s), 2);
    let got = outline(doc(&s), 2);
    for (got, want) in got.iter().zip(wanted(&route, 20.0)) {
        near(*got, want, 1e-3, "along the longer route");
    }
    assert!(number(doc(&s), 2, "Width") > 3.0, "the arrow is longer");
}
