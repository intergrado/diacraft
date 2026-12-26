//! Which member of a shape draws which item of its data graphic once the members no longer stand in the order the graphic made them: each stays with the field it reads
//! (`docs/commands/data.md`), through `Session::execute` as the control channel, the CLI and MCP call the commands.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, RowKey};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, num, shape, user_of, value};
use crate::draw::shapes::edit::drop_shape;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

fn define_fields(s: &mut Session, id: u32, fields: Json) {
    run(s, "shapedata.define", json!({"id": id, "fields": fields}));
}

fn field(label: &str, text: &str) -> Json {
    json!({"label": label, "name": label, "type": "string", "value": text})
}

fn callout(field: &str) -> Json {
    json!({"type": "text", "style": "Text callout", "field": field})
}

/// The members of the shape `host` that draw its data graphic, by their `ID`s, the first item's first as the graphic made them.
fn member_ids(s: &Session, host: u32) -> Vec<u32> {
    shape(s, host).children.iter().rev().filter(|c| user_of(c, "visDGCalloutItem").is_some()).map(|c| c.id).collect()
}

/// What each member of the shape `host` shows, by its `ID`.
fn shows(s: &Session, host: u32) -> BTreeMap<u32, String> {
    let at = CellAddr::in_row("Property", None, RowKey::name("msvCalloutField"), "Value");
    member_ids(s, host).into_iter().map(|id| (id, value(s, 1, id, &at).map(|v| v.text().to_owned()).unwrap_or_default())).collect()
}

fn texts(pairs: &[(u32, &str)]) -> BTreeMap<u32, String> {
    pairs.iter().map(|(id, text)| (*id, (*text).to_owned())).collect()
}

fn place(s: &Session, id: u32) -> (f64, f64) {
    (num(s, id, "PinX"), num(s, id, "PinY"))
}

/// A rectangle with the fields `held` and a data graphic `Trio` of the callouts `items`, whose members' `ID`s come back the first item's first.
fn drawn_with(s: &mut Session, held: &[(&str, &str)], items: &[&str]) -> (u32, Vec<u32>) {
    let id = drop_shape(s, "rectangle", 3.0, 4.0);
    define_fields(s, id, Json::Array(held.iter().map(|(label, text)| field(label, text)).collect()));
    run(s, "data_graphic.define", json!({"name": "Trio", "items": items.iter().map(|f| callout(f)).collect::<Vec<_>>()}));
    run(s, "data_graphic.apply", json!({"graphic": "Trio", "ids": [id]}));
    let made = member_ids(s, id);
    assert_eq!(made.len(), items.len());
    (id, made)
}

/// Fields A, B and C, a callout of each, the second moved by hand.
fn three(s: &mut Session) -> (u32, [u32; 3], (f64, f64)) {
    let (id, made) = drawn_with(s, &[("A", "1"), ("B", "2"), ("C", "3")], &["{A}", "{B}", "{C}"]);
    let made = [made[0], made[1], made[2]];
    run(s, "shape.move", json!({"ids": [made[1]], "dx": 0.5, "dy": 0.75}));
    (id, made, place(s, made[1]))
}

fn front(s: &mut Session, id: u32) {
    run(s, "shape.order", json!({"ids": [id], "to": "front"}));
}

fn put_last_first(s: &mut Session) {
    run(s, "data_graphic.item_move", json!({"name": "Trio", "index": 1, "to": 3}));
}

#[test]
fn a_member_brought_to_the_front_keeps_its_field_when_another_field_is_deleted() {
    let mut s = blank_session();
    let (a, [_, second, third], held) = three(&mut s);
    front(&mut s, second);
    let before = doc(&s).clone();
    define_fields(&mut s, a, json!([{"row": "B"}, {"row": "C"}]));
    assert_eq!(shows(&s, a), texts(&[(second, "2"), (third, "3")]));
    assert_eq!(place(&s, second), held, "the hand's place stays with its field");
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

#[test]
fn a_member_brought_to_the_front_keeps_its_field_when_the_items_are_put_in_another_order() {
    let mut s = blank_session();
    let (a, [first, second, third], held) = three(&mut s);
    front(&mut s, second);
    let steps = snapshot(&s).undo_steps;
    put_last_first(&mut s);
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(shows(&s, a), texts(&[(first, "1"), (second, "2"), (third, "3")]));
    assert_eq!(place(&s, second), held);
    check_session(&s).unwrap();
}

#[test]
fn the_members_keep_their_fields_after_one_is_taken_out_by_hand() {
    let mut s = blank_session();
    let (a, [first, second, third], held) = three(&mut s);
    run(&mut s, "shape.delete", json!({"ids": [third]}));
    put_last_first(&mut s);
    let now = shows(&s, a);
    assert_eq!(now.get(&first).map(String::as_str), Some("1"), "{now:?}");
    assert_eq!(now.get(&second).map(String::as_str), Some("2"), "{now:?}");
    let made = now.iter().filter(|(id, _)| ![first, second].contains(id)).map(|(id, text)| (*id == third, text.clone())).collect::<Vec<_>>();
    assert_eq!(made, [(false, "3".to_owned())], "the item of C is drawn anew: {now:?}");
    assert_eq!(place(&s, second), held);
    check_session(&s).unwrap();
}

/// Two items on one field are told apart by the order their members stand in.
#[test]
fn two_items_on_one_field_keep_their_order_when_a_member_of_another_field_moves() {
    let mut s = blank_session();
    let (a, made) = drawn_with(&mut s, &[("A", "1"), ("B", "2")], &["{A}", "{A}", "{B}"]);
    let [one, two, other] = [made[0], made[1], made[2]];
    run(&mut s, "shape.move", json!({"ids": [one], "dx": 0.5, "dy": 0.75}));
    let held = place(&s, one);
    front(&mut s, other);
    run(&mut s, "data_graphic.item_move", json!({"name": "Trio", "index": 3, "to": 1}));
    assert_eq!(shows(&s, a), texts(&[(one, "1"), (two, "1"), (other, "2")]));
    assert_eq!(place(&s, one), held, "the member moved by hand is still the first item's");
    assert_ne!(place(&s, two), held);
    check_session(&s).unwrap();
}

#[test]
fn a_graphic_of_a_file_keeps_each_member_with_its_field() {
    let mut s = blank_session();
    let (a, [first, second, third], held) = three(&mut s);
    front(&mut s, second);
    let dir = Dir::new();
    let path = dir.path("ties.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    put_last_first(&mut t);
    assert_eq!(shows(&t, a), texts(&[(first, "1"), (second, "2"), (third, "3")]));
    let now = place(&t, second);
    assert!((now.0 - held.0).abs() < 1.0e-6 && (now.1 - held.1).abs() < 1.0e-6, "{now:?} {held:?}");
    check_session(&t).unwrap();
}

/// The fields go and come one after another and then the items are put in another order.
#[test]
fn a_member_moved_by_hand_stays_with_its_field_through_deleted_and_added_fields() {
    let mut s = blank_session();
    let (a, [_, second, _], held) = three(&mut s);
    define_fields(&mut s, a, json!([{"row": "B"}, {"row": "C"}]));
    assert_eq!(shows(&s, a).get(&second).map(String::as_str), Some("2"), "the first field deleted");
    define_fields(&mut s, a, json!([{"row": "B"}]));
    assert_eq!(shows(&s, a), texts(&[(second, "2")]), "the last deleted");
    define_fields(&mut s, a, json!([field("A", "4"), {"row": "B"}]));
    assert_eq!(shows(&s, a).get(&second).map(String::as_str), Some("2"), "one added in front");
    put_last_first(&mut s);
    assert_eq!(shows(&s, a).get(&second).map(String::as_str), Some("2"), "the items in another order");
    assert_eq!(place(&s, second), held);
    check_session(&s).unwrap();
}
