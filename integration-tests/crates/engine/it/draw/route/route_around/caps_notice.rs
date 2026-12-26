//! What a page too large to be read whole for routing says: once, in the answer of the first edit that meets the cut.

use diacraft_engine::Session;
use diacraft_engine::test_support::RouteCap;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::{blank_session, check_session, run};

/// How the sentence starts.
const START: &str = "the page was read in part for routing";

/// The words of each kind of cut, with the counts of the program's caps.
const KINDS: [&str; 5] = [
    "the shapes past the first 10,000 of the page",
    "the connectors past the first 100,000 of the page",
    "the routes of the connectors past the first 400,000 rows of routes",
    "the routes of the connectors of more than 4,096 rows",
    "the glue past the first 400,000 rows",
];

/// The sentences about a page read in part that `answer` carries: in `notes`, or in `groups_left` with the kind `page`.
fn said(answer: &Value) -> Vec<String> {
    let notes = answer["notes"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let left = answer["groups_left"].as_array().into_iter().flatten().filter(|l| l["kind"] == json!("page")).filter_map(|l| l["why"].as_str());
    notes.chain(left).filter(|words| words.starts_with(START)).map(str::to_owned).collect()
}

/// Four boxes joined in twos by two connectors: the boxes, in the order they were dropped.
fn page() -> (Session, [u32; 4]) {
    let mut s = blank_session();
    let boxes = [(1.0, 4.0), (9.0, 4.0), (1.0, 1.0), (9.0, 1.0)].map(|(x, y)| drop_shape(&mut s, "legacy.rectangle", x, y));
    for [a, b] in [[boxes[0], boxes[1]], [boxes[2], boxes[3]]] {
        id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    }
    (s, boxes)
}

fn move_up(s: &mut Session, id: u32, dy: f64) -> Value {
    run(s, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": dy}))
}

fn drop_box(s: &mut Session, x: f64, y: f64) -> Value {
    run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}))
}

#[test]
fn a_move_that_meets_a_cap_says_so_and_the_next_one_does_not() {
    let (mut s, [p, ..]) = page();
    s.lower_route_cap(RouteCap::Shapes, 3);
    let first = move_up(&mut s, p, 0.5);
    let words = said(&first);
    assert_eq!(words.len(), 1, "{first}");
    assert!(words[0].contains(KINDS[0]) && words[0].ends_with("so a route may go through what they hold"), "{}", words[0]);
    let entry = first["groups_left"].as_array().into_iter().flatten().find(|l| l["kind"] == json!("page")).cloned().unwrap_or_default();
    assert_eq!((&entry["page"], &entry["id"]), (&json!(1), &json!(1)), "{first}");
    assert_eq!(said(&move_up(&mut s, p, -0.25)), Vec::<String>::new(), "said once");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn each_kind_of_cut_is_said_in_words_of_its_own() {
    let caps = [(RouteCap::Shapes, 3), (RouteCap::Lines, 1), (RouteCap::RouteRows, 1), (RouteCap::RowsEach, 1), (RouteCap::ConnectRows, 1)];
    for ((cap, to), expected) in caps.into_iter().zip(KINDS) {
        let (mut s, [p, ..]) = page();
        s.lower_route_cap(cap, to);
        let answer = move_up(&mut s, p, 0.5);
        let words = said(&answer);
        assert_eq!(words.len(), 1, "{cap:?}: {answer}");
        for kind in KINDS {
            assert_eq!(words[0].contains(kind), kind == expected, "{cap:?}: {}", words[0]);
        }
    }
}

#[test]
fn a_page_under_the_caps_adds_nothing_to_the_answer() {
    let (mut s, [p, ..]) = page();
    let answer = move_up(&mut s, p, 0.5);
    assert!(answer.get("groups_left").is_none() && answer.get("notes").is_none(), "{answer}");
    s.lower_route_cap(RouteCap::Shapes, 100);
    let answer = move_up(&mut s, p, -0.25);
    assert!(answer.get("groups_left").is_none() && answer.get("notes").is_none(), "{answer}");
}

#[test]
fn a_page_put_below_a_cap_and_past_it_again_says_it_again() {
    let (mut s, [p, ..]) = page();
    s.lower_route_cap(RouteCap::Shapes, 4);
    assert_eq!(said(&move_up(&mut s, p, 0.5)), Vec::<String>::new(), "four boxes are within the cap");
    let dropped = drop_box(&mut s, 5.0, 8.0);
    let extra = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let moved = move_up(&mut s, p, -0.25);
    assert_eq!(said(&dropped).len() + said(&moved).len(), 1, "said once: {dropped} {moved}");
    assert_eq!(said(&run(&mut s, "shape.delete", json!({"ids": [extra]}))), Vec::<String>::new(), "back within the cap");
    let dropped = drop_box(&mut s, 5.0, 8.0);
    let moved = move_up(&mut s, p, 0.25);
    assert_eq!(said(&dropped).len() + said(&moved).len(), 1, "said again: {dropped} {moved}");
}

#[test]
fn undo_and_redo_say_nothing() {
    let (mut s, [p, ..]) = page();
    s.lower_route_cap(RouteCap::Shapes, 3);
    assert_eq!(said(&move_up(&mut s, p, 0.5)).len(), 1);
    for command in ["edit.undo", "edit.redo"] {
        let answer = run(&mut s, command, json!({}));
        assert_eq!(said(&answer), Vec::<String>::new(), "{command}: {answer}");
    }
}

/// A cap that changes makes the next edit read the page again from nothing, as a scene that was let go and read again does.
#[test]
fn a_scene_read_again_for_the_same_drawing_does_not_say_it_again() {
    let (mut s, [p, ..]) = page();
    s.lower_route_cap(RouteCap::Shapes, 3);
    assert_eq!(said(&move_up(&mut s, p, 0.5)).len(), 1);
    s.lower_route_cap(RouteCap::ConnectRows, 1000);
    assert_eq!(said(&move_up(&mut s, p, -0.25)), Vec::<String>::new());
}

#[test]
fn a_batch_of_moves_says_it_once_and_a_new_drawing_says_it_anew() {
    let (mut s, [p, q, ..]) = page();
    s.lower_route_cap(RouteCap::Shapes, 3);
    let one = json!({"command": "shape.move", "params": {"ids": [p], "dx": 0.0, "dy": 0.5}});
    let two = json!({"command": "shape.move", "params": {"ids": [q], "dx": 0.0, "dy": 0.5}});
    let answer = run(&mut s, "command.batch", json!({"commands": [one, two]}));
    assert_eq!(said(&answer).len(), 1, "{answer}");
    run(&mut s, "file.new", json!({}));
    let again = [(1.0, 4.0), (9.0, 4.0), (1.0, 1.0), (9.0, 1.0)].map(|(x, y)| drop_shape(&mut s, "legacy.rectangle", x, y));
    let k = run(&mut s, "connector.add", json!({"from": {"id": again[0], "point": 3}, "to": {"id": again[1], "point": 1}}));
    let moved = move_up(&mut s, again[0], 0.5);
    assert_eq!(said(&k).len() + said(&moved).len(), 1, "{k} {moved}");
}
