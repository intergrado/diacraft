use diacraft_engine::Session;
use serde_json::{Value, json};

use super::*;

fn run(s: &mut Session, id: &str, params: Value) -> u32 {
    let answer = s.execute(id, &params).unwrap_or_else(|error| panic!("{id} {params}: {error}"));
    answer["id"].as_u64().map_or(0, |id| u32::try_from(id).unwrap())
}

/// A page with a rectangle beside a group of a rectangle and a group of two: the rectangle beside, the outer group and the inner one.
fn nested() -> (Session, u32, u32, u32) {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    let mut drop = |x: f64, y: f64| run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}));
    let (a, b, c, beside) = (drop(2.0, 2.0), drop(4.0, 2.0), drop(2.0, 6.0), drop(6.0, 9.0));
    let inner = run(&mut s, "shape.group", json!({"ids": [a, b]}));
    let outer = run(&mut s, "shape.group", json!({"ids": [inner, c]}));
    (s, beside, outer, inner)
}

#[test]
fn the_list_is_the_pages_top_level_or_the_members_of_the_group_with_the_groups_round_them() {
    let (s, beside, outer, inner) = nested();
    let doc = s.document().unwrap();
    let ids = |list: &ShapeList| list.iter().map(|shape| shape.id).collect::<Vec<_>>();
    let (page, top) = Among::of(doc, 1, None).unwrap();
    assert_eq!((page.path_to(1), ids(top), page.groups.len()), (vec![1], vec![outer, beside], 0));
    let (among, members) = Among::of(doc, 1, Some(inner)).unwrap();
    assert_eq!(among.groups.len(), 2, "the inner group and the outer one");
    let second = ShapeRef { owner: Owner::Page(1), path: among.path_to(1) };
    assert_eq!(doc.shape(&second).unwrap().id, ids(members)[1]);
    assert_eq!(among.below(among.groups[0]).len(), 3, "a member's own pose comes before those of the groups round it");
    assert!(Among::of(doc, 1, Some(4000)).is_none() && Among::of(doc, 9, None).is_none());
}

#[test]
fn what_was_read_of_a_group_holds_only_while_the_groups_round_it_stand_as_they_did() {
    let (mut s, beside, outer, inner) = nested();
    let read = |s: &Session| Among::of(s.document().unwrap(), 1, Some(inner)).unwrap().0;
    let before = read(&s);
    run(&mut s, "shape.move", json!({"ids": [beside], "dx": 1.0, "dy": 0.0}));
    assert!(before.carries_as(&read(&s)), "a shape beside the group moved");
    run(&mut s, "shape.move", json!({"ids": [outer], "dx": 1.0, "dy": 0.0}));
    assert!(!before.carries_as(&read(&s)), "the group round it moved, and its members with it");
}
