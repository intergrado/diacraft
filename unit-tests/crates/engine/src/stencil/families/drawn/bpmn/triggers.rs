//! An event's trigger or result is in the general Shape Data row and in one row for each type of event, and one step writes them all:
//! the marker, which reads the general row, follows the row the Shape Data window shows.

use super::activity::choose;
use super::figures::{EVENT_MASTERS, FILES, KINDS, event_of, reopened};
use super::ticks::EVENT;
use super::*;
use crate::draw::actions::{Behaviour, Literal, Local, apply};
use crate::stencil::flowchart_tests::Dir;

const GENERAL: &str = "BpmnTriggerOrResult";
const START: &str = "BpmnTriggerOrResult_Start";
/// The rows that hold a trigger, the general one first.
const ROWS: [&str; 7] = [
    GENERAL,
    START,
    "BpmnTriggerOrResult_Intermediate",
    "BpmnTriggerOrResult_End_Throwing",
    "BpmnTriggerOrResult_End",
    "BpmnTriggerOrResult_Start_NonInterrupting",
    "BpmnTriggerOrResult_Intermediate_NonInterrupting",
];

fn word(s: &mut Session, id: u32, row: &str) -> String {
    let page = first_page(s);
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": format!("Prop.{row}") }))["value"].as_str().unwrap_or_default().to_owned()
}

fn formula(s: &mut Session, id: u32, row: &str) -> String {
    let page = first_page(s);
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": format!("Prop.{row}") }))["formula"].as_str().unwrap_or_default().to_owned()
}

/// What the general row and the row `typed` hold.
fn pair(s: &mut Session, id: u32, typed: &str) -> [String; 2] {
    [word(s, id, GENERAL), word(s, id, typed)]
}

fn write_cell(s: &mut Session, id: u32, row: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({ "id": id, "cell": format!("Prop.{row}"), "formula": formula }));
}

fn undo(s: &mut Session) {
    run(s, "edit.undo", json!({}));
}

#[test]
fn a_trigger_item_and_the_shape_data_row_of_the_type_both_write_both_rows_in_one_step() {
    let (mut s, shape) = one("bpmn.start-event");
    assert_eq!(pair(&mut s, shape, START), ["None", "None"]);
    choose(&mut s, shape, "Message");
    assert_eq!(pair(&mut s, shape, START), ["Message", "Message"], "Trigger/Result > Message");
    let envelope = picture(&s);
    set_data(&mut s, shape, START, json!("Timer"));
    assert_eq!(pair(&mut s, shape, START), ["Timer", "Timer"], "Timer in the Shape Data window");
    let (mut native, other) = one("bpmn.start-event");
    choose(&mut native, other, "Timer");
    assert_eq!(difference(&picture(&native), &picture(&s)), None, "the timer's marker");
    undo(&mut s);
    assert_eq!(pair(&mut s, shape, START), ["Message", "Message"], "one undo takes the whole choice back");
    assert_eq!(difference(&envelope, &picture(&s)), None);
    undo(&mut s);
    assert_eq!(pair(&mut s, shape, START), ["None", "None"], "and one the menu's");
}

/// A choice in the row the window shows draws the marker of that trigger for each type of event, on all three masters, and gives the rows of the other types the same word.
#[test]
fn a_trigger_set_in_the_row_of_the_type_draws_its_marker_on_every_event() {
    for master in EVENT_MASTERS {
        for kind in &KINDS {
            let (mut s, shape) = event_of(master, kind);
            let (mut native, other) = event_of(kind.native, kind);
            for (row, label) in kind.triggers {
                let what = format!("{master} set to {}: {label}", kind.word);
                set_data(&mut s, shape, kind.data_row, json!(label));
                assert_eq!(pair(&mut s, shape, kind.data_row), [*label, *label], "{what}");
                choose(&mut native, other, row);
                assert_eq!(pair(&mut native, other, kind.data_row), [*label, *label], "{what}, by the menu");
                assert_eq!(difference(&picture(&native), &picture(&s)), None, "{what}: the marker");
            }
            let held: Vec<String> = ROWS.iter().map(|row| word(&mut s, shape, row)).collect();
            let last = kind.triggers.last().map_or("None", |(_, label)| *label);
            assert!(held.iter().all(|one_word| one_word == last), "{master} set to {}: {held:?}", kind.word);
        }
    }
}

/// `shapedata.set` of the general row, which the window hides, writes the row of the type too.
#[test]
fn the_general_row_set_in_the_shape_data_writes_the_row_of_the_type() {
    let (mut s, shape) = one("bpmn.end-event");
    set_data(&mut s, shape, GENERAL, json!("Error"));
    assert_eq!(pair(&mut s, shape, "BpmnTriggerOrResult_End"), ["Error", "Error"]);
    set_data(&mut s, shape, GENERAL, json!(""));
    assert_eq!(pair(&mut s, shape, "BpmnTriggerOrResult_End"), ["", ""], "a cleared field clears both");
}

/// The value is checked against the list of the row it is given to, and the other row takes it whatever its list holds: a Start Event set to End has no Terminate in its general list.
#[test]
fn the_other_row_takes_a_trigger_its_list_lacks_and_the_named_row_does_not() {
    let (mut s, shape) = one("bpmn.start-event");
    choose(&mut s, shape, "End");
    set_data(&mut s, shape, "BpmnTriggerOrResult_End", json!("Terminate"));
    assert_eq!(pair(&mut s, shape, "BpmnTriggerOrResult_End"), ["Terminate", "Terminate"]);
    let refused = s.execute("shapedata.set", &json!({ "id": shape, "row": GENERAL, "value": "Terminate" })).unwrap_err().to_string();
    assert!(refused.contains("is not one of the items of this list"), "{refused}");
    let refused = s.execute("shapedata.set", &json!({ "id": shape, "row": "BpmnTriggerOrResult_End", "value": "Timer" })).unwrap_err().to_string();
    assert!(refused.contains("is not one of the items of this list"), "{refused}");
    assert_eq!(pair(&mut s, shape, "BpmnTriggerOrResult_End"), ["Terminate", "Terminate"], "a refusal changes nothing");
}

/// Several values in one call: the type given with the trigger says which row is the event's, and of two triggers the later holds for both rows.
#[test]
fn values_given_together_leave_both_rows_with_one_trigger() {
    let (mut s, shape) = one("bpmn.start-event");
    let both = json!([{ "row": "BpmnTriggerOrResult", "value": "Error" }, { "row": "BpmnEventType", "value": "End" }]);
    run(&mut s, "shapedata.set", json!({ "id": shape, "values": both }));
    assert_eq!(pair(&mut s, shape, "BpmnTriggerOrResult_End"), ["Error", "Error"]);
    assert_eq!(word(&mut s, shape, START), "Error", "the row of the type it had");
    let two = json!([{ "row": "BpmnTriggerOrResult", "value": "Message" }, { "row": "BpmnTriggerOrResult_End", "value": "Signal" }]);
    run(&mut s, "shapedata.set", json!({ "id": shape, "values": two }));
    assert_eq!(pair(&mut s, shape, "BpmnTriggerOrResult_End"), ["Signal", "Signal"]);
    let bad = json!([{ "row": "BpmnTriggerOrResult", "value": "Orbit" }, { "row": "BpmnTriggerOrResult_End", "value": "Message" }]);
    assert!(s.execute("shapedata.set", &json!({ "id": shape, "values": bad })).is_err(), "each value given is one of its list");
    assert_eq!(pair(&mut s, shape, "BpmnTriggerOrResult_End"), ["Signal", "Signal"]);
    let answer = run(&mut s, "shapedata.set", json!({ "id": shape, "row": "BpmnTriggerOrResult_End", "value": "Signal" }));
    assert_eq!(answer["changed"], false, "the value both hold is no undo step");
}

/// A value given to the row of another type of event goes to every trigger row. A row of the event's documentation changes itself alone.
#[test]
fn a_row_of_another_type_of_event_gives_its_value_to_all_rows_and_documentation_changes_alone() {
    let (mut s, shape) = one("bpmn.start-event");
    choose(&mut s, shape, "Message");
    set_data(&mut s, shape, "BpmnTriggerOrResult_End", json!("Error"));
    assert_eq!(ROWS.map(|row| word(&mut s, shape, row)), ["Error"; 7].map(str::to_owned));
    set_data(&mut s, shape, "BpmnTriggerOrResult_Start_NonInterrupting", json!("Timer"));
    set_data(&mut s, shape, "BpmnDocumentation", json!("Orders"));
    assert_eq!(ROWS.map(|row| word(&mut s, shape, row)), ["Timer"; 7].map(str::to_owned));
}

/// A row whose formula names the other row keeps it, whichever of the two is set and by whatever means, and shows the trigger.
#[test]
fn a_row_that_follows_the_other_by_a_formula_is_left_to_it() {
    for link in ["Prop.BpmnTriggerOrResult", "SETATREF(Prop.BpmnTriggerOrResult)", "GUARD(Prop.BpmnTriggerOrResult)"] {
        let (mut s, shape) = one("bpmn.start-event");
        write_cell(&mut s, shape, START, link);
        choose(&mut s, shape, "Message");
        assert_eq!(pair(&mut s, shape, START), ["Message", "Message"], "{link}: the menu");
        set_data(&mut s, shape, GENERAL, json!("Signal"));
        assert_eq!(pair(&mut s, shape, START), ["Signal", "Signal"], "{link}: the general row");
        set_data(&mut s, shape, START, json!("Timer"));
        assert_eq!(pair(&mut s, shape, START), ["Timer", "Timer"], "{link}: the row itself");
        assert_eq!(formula(&mut s, shape, START), link, "the link stays");
        assert!(s.execute("shapedata.set", &json!({ "id": shape, "row": START, "value": "Orbit" })).is_err(), "{link}: its list is asked");
    }
    let (mut s, shape) = one("bpmn.start-event");
    write_cell(&mut s, shape, GENERAL, "Prop.BpmnTriggerOrResult_Start");
    choose(&mut s, shape, "Message");
    assert_eq!((pair(&mut s, shape, START), formula(&mut s, shape, GENERAL)), (["Message", "Message"].map(str::to_owned), format!("Prop.{START}")));
}

/// The ShapeSheet window, and a command that writes a cell by its name, change that cell alone.
#[test]
fn a_cell_written_by_its_name_changes_alone() {
    let (mut s, shape) = one("bpmn.start-event");
    write_cell(&mut s, shape, START, "\"Timer\"");
    assert_eq!(pair(&mut s, shape, START), ["None", "Timer"]);
    write_cell(&mut s, shape, GENERAL, "\"Message\"");
    assert_eq!(pair(&mut s, shape, START), ["Message", "Timer"]);
    choose(&mut s, shape, "Message");
    assert_eq!(pair(&mut s, shape, START), ["Message", "Message"], "the item puts the rows right though the general one holds its word already");
}

/// The rows of a shape decide, not its master: an event whose type is no word of the notation takes the trigger in every row it holds, and one without the row of its type takes it in the general row.
#[test]
fn an_event_with_no_row_for_its_type_takes_the_trigger_in_the_general_row() {
    let (mut s, shape) = one("bpmn.start-event");
    write_cell(&mut s, shape, "BpmnEventType", "\"Orbit\"");
    choose(&mut s, shape, "Message");
    set_data(&mut s, shape, GENERAL, json!("Timer"));
    assert_eq!(pair(&mut s, shape, START), ["Timer", "Timer"], "every trigger row it holds");

    let (mut s, shape) = one("bpmn.start-event");
    let page = first_page(&s);
    run(&mut s, "sheet.delete_row", json!({ "id": shape, "page": page, "section": "Property", "row": START }));
    choose(&mut s, shape, "Message");
    assert_eq!(word(&mut s, shape, GENERAL), "Message");
    set_data(&mut s, shape, GENERAL, json!("Timer"));
    assert_eq!(word(&mut s, shape, GENERAL), "Timer");
}

/// Makes the master of the shape `id` the one of an earlier release: its identity is ordinal `was`, and its menu rows have no tick cells.
fn make_old(s: &mut Session, id: u32, was: u16) {
    let page = first_page(s);
    s.edit_view("test", |doc| {
        let held = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap().master.unwrap();
        let at = doc.masters.iter().position(|master| master.id == held).unwrap();
        let mut old = diacraft_doc::Master::clone(doc.master(held).unwrap());
        old.unique_id = Some(base_id(was).as_str().into());
        old.raw = diacraft_doc::RawAttrs::new();
        old.raw.push("BaseID", &base_id(was));
        let figure = std::sync::Arc::make_mut(old.shapes.get_mut(0).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut figure.sheet);
        for row in EVENT.concat() {
            sheet.remove_cell(&CellAddr::in_row("Actions", None, diacraft_doc::RowKey::name(row), "Checked"));
        }
        *doc.masters.get_mut(at).unwrap() = std::sync::Arc::new(old);
        Ok(((), true))
    })
    .unwrap();
}

/// An event of a drawing made by an earlier release keeps the master it was dropped from. Its trigger is one choice too, from the Shape Data window and by what the menu's item does.
#[test]
fn an_event_with_the_master_of_an_earlier_release_holds_its_trigger_in_both_rows() {
    for (master, was, typed) in [
        ("bpmn.start-event", 51, START),
        ("bpmn.end-event", 52, "BpmnTriggerOrResult_End"),
        ("bpmn.intermediate-event", 53, "BpmnTriggerOrResult_Intermediate"),
    ] {
        let (mut s, shape) = one(master);
        make_old(&mut s, shape, was);
        set_data(&mut s, shape, typed, json!("Signal"));
        assert_eq!(pair(&mut s, shape, typed), ["Signal", "Signal"], "{master}: the Shape Data window");
        let page = first_page(&s);
        let message = Behaviour::Choose { cell: Local::Prop(GENERAL), value: Literal::Text("Message") };
        s.edit_view("test", |doc| Ok((apply::run(doc, (page, shape), "Message", message, &[], 0).unwrap(), true))).unwrap();
        assert_eq!(pair(&mut s, shape, typed), ["Message", "Message"], "{master}: the menu's item");
    }
}

/// Both rows are in the file, and the rule holds in a drawing that is opened again.
#[test]
fn both_rows_are_kept_by_a_save_and_go_on_together() {
    let dir = Dir::new();
    for name in FILES {
        let (mut s, shape) = one("bpmn.intermediate-event");
        let typed = "BpmnTriggerOrResult_Intermediate";
        set_data(&mut s, shape, typed, json!("Link"));
        let (mut again, shape) = reopened(&mut s, &dir, name);
        assert_eq!(pair(&mut again, shape, typed), ["Link", "Link"], "{name}");
        assert_eq!(difference(&picture(&s), &picture(&again)), None, "{name}: the marker");
        set_data(&mut again, shape, typed, json!("Cancel"));
        assert_eq!(pair(&mut again, shape, typed), ["Cancel", "Cancel"], "{name}: set after the reopen");
    }
}
