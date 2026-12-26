//! The pages of the card: which start ticked, what the two buttons tick and how a row reads.

use serde_json::{Value, json};

use super::{Mark, PageList, label_of, mark_of};

fn answer(chosen: Value, bpmn: [bool; 3]) -> Value {
    let pages: Vec<Value> = (1..=3)
        .zip(bpmn)
        .map(|(id, bpmn)| json!({"id": id, "name": format!("Page-{id}"), "bpmn": bpmn, "elements": if id == 3 { Value::Null } else { Value::from(id) }}))
        .collect();
    json!({"options": {"pages": chosen}, "pages": pages})
}

#[test]
fn the_pages_of_the_answer_start_ticked_as_the_engine_would_take_them() {
    assert_eq!(PageList::read(&answer(json!([2]), [true, true, false])).ticked(), [2]);
    assert_eq!(PageList::read(&answer(json!("all"), [true, true, false])).ticked(), [1, 2, 3]);
    assert_eq!(PageList::read(&json!({})).ticked(), Vec::<u32>::new());
}

#[test]
fn all_process_pages_ticks_the_bpmn_pages_and_every_page_when_none_holds_bpmn() {
    let mut list = PageList::read(&answer(json!([3]), [true, false, false]));
    list.tick_process_pages();
    assert_eq!(list.ticked(), [1]);
    let mut list = PageList::read(&answer(json!([]), [false, false, false]));
    list.tick_process_pages();
    assert_eq!(list.ticked(), [1, 2, 3]);
    list.tick_none();
    assert!(list.ticked().is_empty());
}

#[test]
fn a_row_reads_as_the_name_with_the_number_of_elements() {
    let list = PageList::read(&answer(json!([1]), [true, true, false]));
    let labels: Vec<String> = list.rows.iter().map(label_of).collect();
    assert_eq!(labels, ["Page-1 (1 element)", "Page-2 (2 elements)", "Page-3"]);
    assert_eq!(mark_of(&list.rows[0]), Mark::On);
    assert_eq!(mark_of(&list.rows[1]), Mark::Off);
}

#[test]
fn the_state_says_each_page() {
    let list = PageList::read(&answer(json!([1]), [true, false, false]));
    assert_eq!(list.state()[0], json!({"id": 1, "name": "Page-1", "elements": 1, "ticked": true}));
    assert_eq!(list.state()[2], json!({"id": 3, "name": "Page-3", "elements": null, "ticked": false}));
}
