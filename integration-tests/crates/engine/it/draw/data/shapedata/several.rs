//! Shape Data of several shapes at once (`shapedata.list` and `shapedata.set` with `ids`): the rows are those of the first shape named that has some, a row says where another
//! shape holds another value, and a value given goes to every shape that has a row of that name, in one undo step. A guide, a connector and a shape with no rows are passed over, and a
//! shape that does not take the value keeps its own and the answer says why.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::data::shapedata::{refused, set, value_of, with_rows};
use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, check_session, run, snapshot};

/// Two Processes with a Cost of 5 and a Decision with a Cost of 7: the seven rows of a flowchart shape on each.
fn three() -> (Session, [u32; 3]) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "process", 2.0, 2.0);
    let b = drop_shape(&mut s, "process", 4.0, 2.0);
    let c = drop_shape(&mut s, "decision", 6.0, 2.0);
    set(&mut s, a, "Cost", "5");
    set(&mut s, b, "Cost", "5");
    set(&mut s, c, "Cost", "7");
    (s, [a, b, c])
}

fn list(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "shapedata.list", json!({ "ids": ids }))
}

fn set_all(s: &mut Session, ids: &[u32], row: &str, value: &str) -> Json {
    run(s, "shapedata.set", json!({ "ids": ids, "row": row, "value": value }))
}

/// The rows of the fields that say another shape holds another value.
fn differing(listed: &Json) -> Vec<String> {
    let fields = listed["fields"].as_array().unwrap();
    fields.iter().filter(|f| f["differs"] == true).map(|f| f["row"].as_str().unwrap().to_owned()).collect()
}

fn rows_of(listed: &Json) -> Vec<String> {
    listed["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect()
}

fn ids_of(value: &Json) -> Vec<u64> {
    value.as_array().map(|list| list.iter().filter_map(Json::as_u64).collect()).unwrap_or_default()
}

fn wide(ids: &[u32]) -> Vec<u64> {
    ids.iter().map(|&id| u64::from(id)).collect()
}

fn costs(s: &Session, ids: &[u32]) -> Vec<String> {
    ids.iter().map(|&id| value_of(s, id, "Cost", "Value").unwrap_or_default()).collect()
}

fn undo_steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

#[test]
fn several_shapes_list_the_rows_of_the_first_and_mark_the_one_that_another_holds_differently() {
    let (mut s, [a, b, c]) = three();
    let listed = list(&mut s, &[a, b, c]);
    assert_eq!(listed["id"], u64::from(a), "the first shape named gives the rows");
    assert_eq!(rows_of(&listed), ["Cost", "ProcessNumber", "Owner", "Function", "StartDate", "EndDate", "Status"]);
    assert_eq!(listed["fields"][0]["shown"], "$5.00", "its own value");
    assert_eq!(differing(&listed), ["Cost"], "only the Decision's cost is another");
    assert!(differing(&list(&mut s, &[a, b])).is_empty(), "two Processes agree on every row");
    check_session(&s).unwrap();
}

#[test]
fn the_shape_named_first_gives_the_rows_and_the_values() {
    let (mut s, [a, _, c]) = three();
    let listed = list(&mut s, &[c, a]);
    assert_eq!((listed["id"].as_u64(), listed["fields"][0]["shown"].as_str()), (Some(u64::from(c)), Some("$7.00")));
    assert_eq!(differing(&listed), ["Cost"]);
}

#[test]
fn a_shape_with_no_rows_counts_for_nothing_and_the_first_with_some_gives_the_rows() {
    let (mut s, [a, _, _]) = three();
    let plain = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    for ids in [[plain, a], [a, plain]] {
        let listed = list(&mut s, &ids);
        assert_eq!(listed["id"], u64::from(a), "{ids:?}");
        assert!(differing(&listed).is_empty(), "{ids:?}: the rectangle has no row to differ");
    }
    let answer = set_all(&mut s, &[plain, a], "Owner", "Ann");
    assert_eq!(ids_of(&answer["ids"]), wide(&[a]), "the rectangle gets no row");
    assert_eq!(value_of(&s, plain, "Owner", "Value"), None);
    assert_eq!(value_of(&s, a, "Owner", "Value").as_deref(), Some("Ann"));
    check_session(&s).unwrap();
}

#[test]
fn a_value_typed_goes_to_every_shape_in_one_step_that_undo_takes_back() {
    let (mut s, [a, b, c]) = three();
    let ids = [a, b, c];
    let before = undo_steps(&s);
    let answer = set_all(&mut s, &ids, "Cost", "9");
    assert_eq!(ids_of(&answer["ids"]), wide(&ids));
    assert_eq!((answer["changed"].as_bool(), answer["values"].as_u64()), (Some(true), Some(3)));
    assert_eq!(costs(&s, &ids), ["9.0000"; 3]);
    assert_eq!(undo_steps(&s), before + 1, "one step for all of them");
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Shape Data"));
    assert!(differing(&list(&mut s, &ids)).is_empty(), "they agree now");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(costs(&s, &ids), ["5.0000", "5.0000", "7.0000"]);
    check_session(&s).unwrap();
}

#[test]
fn the_value_they_all_hold_already_is_no_step() {
    let (mut s, [a, b, _]) = three();
    let before = undo_steps(&s);
    let answer = set_all(&mut s, &[a, b], "Cost", "5");
    assert_eq!((answer["changed"].as_bool(), undo_steps(&s)), (Some(false), before));
    assert_eq!(ids_of(&answer["ids"]), wide(&[a, b]), "they hold the value");
}

#[test]
fn a_shape_whose_field_does_not_take_the_value_keeps_its_own_and_the_answer_says_why() {
    let (mut s, [a, b, c]) = three();
    for (id, items) in [(a, "Gold;Silver"), (b, "Gold;Silver"), (c, "Silver;Bronze")] {
        with_rows(&mut s, id, &[("Tier", &[("Type", "1"), ("Format", items), ("Value", "Silver")])]);
    }
    let before = undo_steps(&s);
    let answer = set_all(&mut s, &[a, b, c], "Tier", "Gold");
    assert_eq!(ids_of(&answer["ids"]), wide(&[a, b]));
    let kept = answer["kept"].as_array().unwrap();
    assert_eq!((kept.len(), ids_of(&kept[0]["ids"])), (1, wide(&[c])));
    let why = kept[0]["why"].as_str().unwrap();
    assert!(why.contains("Gold") && why.contains("Silver, Bronze"), "it says which value and which list: {why}");
    assert_eq!(value_of(&s, c, "Tier", "Value").as_deref(), Some("Silver"), "it keeps its own");
    assert_eq!(value_of(&s, a, "Tier", "Value").as_deref(), Some("Gold"));
    assert_eq!(undo_steps(&s), before + 1);
    check_session(&s).unwrap();
}

#[test]
fn a_value_that_no_shape_takes_is_refused_in_words_and_is_no_step() {
    let (mut s, [a, b, _]) = three();
    for id in [a, b] {
        with_rows(&mut s, id, &[("Tier", &[("Type", "1"), ("Format", "Gold;Silver"), ("Value", "Silver")])]);
    }
    let words = refused(&mut s, "shapedata.set", json!({"ids": [a, b], "row": "Tier", "value": "Bronze"}));
    assert!(words.contains("Bronze") && words.contains("Gold, Silver"), "{words}");
    // A number's field takes no word, and a row that none of them has takes nothing.
    let words = refused(&mut s, "shapedata.set", json!({"ids": [a, b], "row": "ProcessNumber", "value": "seven"}));
    assert!(words.contains("seven"), "{words}");
    let words = refused(&mut s, "shapedata.set", json!({"ids": [a, b], "row": "Nothing", "value": "1"}));
    assert!(words.contains("Nothing"), "{words}");
}

#[test]
fn several_values_at_once_go_to_the_shapes_that_have_their_rows() {
    let (mut s, [a, b, _]) = three();
    let plain = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    with_rows(&mut s, plain, &[("Owner", &[("Type", "0"), ("Value", "Zed")])]);
    let answer = run(
        &mut s,
        "shapedata.set",
        json!({"ids": [a, b, plain], "values": [{"row": "Owner", "value": "Ann"}, {"row": "Function", "value": "Sales"}]}),
    );
    assert_eq!(ids_of(&answer["ids"]), wide(&[a, b, plain]));
    assert_eq!(value_of(&s, plain, "Owner", "Value").as_deref(), Some("Ann"));
    assert_eq!(value_of(&s, plain, "Function", "Value"), None, "it has no such row and gets none");
    assert_eq!(value_of(&s, b, "Function", "Value").as_deref(), Some("Sales"));
}

#[test]
fn a_row_is_found_by_its_name_whatever_its_case() {
    let (mut s, [a, _, _]) = three();
    let other = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    with_rows(&mut s, other, &[("owner", &[("Type", "0"), ("Value", "Zed")])]);
    assert_eq!(differing(&list(&mut s, &[a, other])), ["Owner"], "Zed is not the empty owner of the Process");
    set_all(&mut s, &[a, other], "Owner", "Ann");
    assert_eq!(value_of(&s, other, "owner", "Value").as_deref(), Some("Ann"));
}

#[test]
fn a_shape_on_a_locked_layer_is_left_as_it_is_and_named() {
    let (mut s, [a, b, c]) = three();
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [b], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    let answer = set_all(&mut s, &[a, b, c], "Cost", "9");
    assert_eq!((ids_of(&answer["ids"]), ids_of(&answer["locked"])), (wide(&[a, c]), wide(&[b])));
    let says = answer["says"].as_str().unwrap();
    assert!(says.contains("Held") && says.contains("not changed"), "{says}");
    assert_eq!(costs(&s, &[a, b, c]), ["9.0000", "5.0000", "9.0000"]);
    // With the locked shape alone, or only locked shapes, the call is refused and changes nothing.
    let words = refused(&mut s, "shapedata.set", json!({"ids": [b], "row": "Cost", "value": "3"}));
    assert!(words.contains("Held") && words.contains("unlock"), "{words}");
    check_session(&s).unwrap();
}

#[test]
fn a_shape_locked_against_changes_of_its_fields_still_takes_a_value_as_it_does_alone() {
    let (mut s, [a, b, _]) = three();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": b, "cell": "LockCustProp", "formula": "1"}));
    let answer = set_all(&mut s, &[a, b], "Cost", "9");
    assert_eq!(ids_of(&answer["ids"]), wide(&[a, b]), "LockCustProp bars no value");
    assert!(answer.get("locked").is_none(), "{answer}");
}

#[test]
fn a_value_under_a_guard_is_replaced_as_it_is_for_one_shape() {
    let (mut s, [a, b, _]) = three();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": b, "cell": "Prop.Cost", "formula": "GUARD(3)"}));
    let answer = set_all(&mut s, &[a, b], "Cost", "9");
    assert_eq!(ids_of(&answer["ids"]), wide(&[a, b]));
    assert_eq!(costs(&s, &[a, b]), ["9.0000"; 2]);
}

#[test]
fn a_guide_and_a_connector_are_passed_over() {
    let (mut s, [a, b, _]) = three();
    let guide = run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3}))["id"].as_u64().unwrap();
    let line = run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap();
    with_rows(&mut s, u32::try_from(line).unwrap(), &[("Cost", &[("Type", "7"), ("Value", "1"), ("Label", "Cost")])]);
    let ids = [u32::try_from(guide).unwrap(), u32::try_from(line).unwrap(), a, b];
    let listed = list(&mut s, &ids);
    assert_eq!(listed["id"], u64::from(a), "neither the guide nor the connector gives the rows");
    assert!(differing(&listed).is_empty(), "the connector's cost counts for nothing");
    let answer = set_all(&mut s, &ids, "Cost", "9");
    assert_eq!(ids_of(&answer["ids"]), wide(&[a, b]));
    assert_eq!(value_of(&s, ids[1], "Cost", "Value").as_deref(), Some("1"), "the connector keeps its own");
    check_session(&s).unwrap();
}

#[test]
fn id_and_ids_are_not_both_given() {
    let (mut s, [a, b, _]) = three();
    let listing = json!({"id": a, "ids": [a, b]});
    let writing = json!({"id": a, "ids": [a, b], "row": "Cost", "value": "1"});
    for (command, params) in [("shapedata.list", listing), ("shapedata.set", writing)] {
        let words = refused(&mut s, command, params);
        assert!(words.contains("`id` or `ids`"), "{command}: {words}");
    }
    let words = refused(&mut s, "shapedata.set", json!({"ids": [a, 999], "row": "Cost", "value": "1"}));
    assert!(words.contains("999"), "{words}");
    let words = refused(&mut s, "shapedata.list", json!({"ids": []}));
    assert!(words.contains("`ids`"), "{words}");
}

/// A drawing of `count` shapes, instances of a master of one field `Owner`.
fn many(count: u32) -> (Session, Vec<u32>) {
    let master = ShapeBuilder::new(1).row_cell("Property", None, RowKey::name("Owner"), "Value", "Zed");
    let mut page = PageBuilder::new();
    for i in 0..count {
        page = page.shape(ShapeBuilder::new(i + 1).master(1));
    }
    let doc: Document = DocBuilder::new().master(1, MasterBuilder::new().shape(master)).page(1, page).build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    (s, (1..=count).collect())
}

#[test]
fn ten_thousand_shapes_are_listed_and_written_in_one_step() {
    let (mut s, ids) = many(10_000);
    let listed = list(&mut s, &ids);
    assert_eq!((listed["id"].as_u64(), rows_of(&listed)), (Some(1), vec!["Owner".to_owned()]));
    assert!(differing(&listed).is_empty());
    let before = undo_steps(&s);
    let answer = set_all(&mut s, &ids, "Owner", "Ann");
    assert_eq!((ids_of(&answer["ids"]).len(), answer["values"].as_u64()), (10_000, Some(10_000)));
    assert_eq!(undo_steps(&s), before + 1);
    assert_eq!(value_of(&s, 10_000, "Owner", "Value").as_deref(), Some("Ann"));
    assert!(differing(&list(&mut s, &ids)).is_empty());
    // With the first half on a locked layer, which is more shapes than the other commands name, the other half is still written.
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": &ids[..5_000], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    let answer = set_all(&mut s, &ids, "Owner", "Bea");
    assert_eq!((ids_of(&answer["ids"]).len(), ids_of(&answer["locked"]).len()), (5_000, 5_000));
    assert_eq!(value_of(&s, 10_000, "Owner", "Value").as_deref(), Some("Bea"));
    assert_eq!(value_of(&s, 1, "Owner", "Value").as_deref(), Some("Ann"));
}
