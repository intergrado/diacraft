use serde_json::{Value, json};

use super::*;
use crate::Session;

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|error| panic!("{id} {params}: {error}"))
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A drawing whose page 1 has a rectangle beside a group of a rectangle and a group of two: the rectangle beside, the outer group and the inner one.
fn nested() -> (Session, u32, u32, u32) {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    let mut drop = |x: f64, y: f64| id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y})));
    let (a, b, c, beside) = (drop(2.0, 2.0), drop(4.0, 2.0), drop(2.0, 6.0), drop(6.0, 9.0));
    let inner = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let outer = id_of(&run(&mut s, "shape.group", json!({"ids": [inner, c]})));
    (s, beside, outer, inner)
}

fn ids(list: &ShapeList) -> Vec<u32> {
    list.iter().map(|shape| shape.id).collect()
}

#[test]
fn a_group_is_in_use_on_its_own_page_and_no_longer_than_what_enter_gave_lives() {
    let (of_one, of_two) = (Inside { page: 1, group: 7 }, Inside { page: 1, group: 9 });
    assert_eq!(Inside::group_on(1), None);
    {
        let _outer = of_one.enter();
        assert_eq!((Inside::group_on(1), Inside::group_on(2)), (Some(7), None));
        {
            let _inner = of_two.enter();
            assert_eq!(Inside::group_on(1), Some(9));
            let _the_page = Inside::enter_as(1, None);
            assert_eq!(Inside::group_on(1), None, "the page itself, whatever was in use");
        }
        assert_eq!(Inside::group_on(1), Some(7), "the outer one is in use again");
    }
    assert_eq!(Inside::group_on(1), None);
}

#[test]
fn the_list_is_the_pages_top_level_or_the_members_of_the_group_however_deep_it_lies() {
    let (s, beside, outer, inner) = nested();
    let doc = s.document().unwrap();
    let (path, top) = list(doc, 1, None).unwrap();
    assert_eq!((path, ids(top)), (vec![], vec![outer, beside]));
    let (path, members) = list(doc, 1, Some(inner)).unwrap();
    let at = place(1, &path, 1).unwrap();
    assert_eq!(doc.shape(&at).unwrap().id, ids(members)[1], "the place in the list is the place on the page");
    assert_eq!(at.path.len(), 3);
    assert!(list(doc, 1, Some(4000)).is_none() && list(doc, 9, None).is_none(), "a group or a page that is not there has no list");
}

#[test]
fn what_an_edit_puts_on_the_page_goes_into_the_group_in_use_through_every_group_round_it() {
    let (mut s, beside, outer, inner) = nested();
    let mut next = s.document().unwrap().clone();
    // Without the shape beside the groups, which is then as new as one an edit has just made.
    run(&mut s, "shape.delete", json!({"ids": [beside]}));
    let before = s.document().unwrap().clone();
    gather(&mut next, &before).unwrap();
    assert_eq!(ids(&next.page(1).unwrap().shapes), [outer, beside], "nothing is done with no group in use");
    let _inside = Inside { page: 1, group: inner }.enter();
    gather(&mut next, &before).unwrap();
    assert_eq!(ids(&next.page(1).unwrap().shapes), [outer]);
    assert_eq!(ids(list(&next, 1, Some(inner)).unwrap().1).last(), Some(&beside), "the front member of the inner group");
}

#[test]
fn a_group_that_is_gone_takes_nothing() {
    let (s, beside, ..) = nested();
    let mut doc = s.document().unwrap().clone();
    take_in(&mut doc, 1, 4000, &[beside]).unwrap();
    assert_eq!(doc.pages, s.document().unwrap().pages);
}
