//! Linked data that gives a BPMN shape its trigger, its type of event or its type of activity: the rows that go with the
//! linked one follow in the same step, only the linked row is marked as linked, and a GUARD holds.

use super::*;
use crate::support::native_common::Dir;

const GENERAL: &str = "BpmnTriggerOrResult";
const INTERMEDIATE: &str = "BpmnTriggerOrResult_Intermediate";
const THROWING: &str = "BpmnTriggerOrResult_End_Throwing";

/// The sentence that says a type of event lacks the trigger `name`.
fn no_trigger(name: &str) -> String {
    format!("This type of event has no {name} trigger. The trigger is now None.")
}

fn drop_bpmn(s: &mut Session, master: &str, x: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({ "master": master, "stencil": "bpmn", "page": 1, "x": x, "y": 4.0 }));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn event(s: &mut Session, x: f64) -> u32 {
    drop_bpmn(s, "bpmn.intermediate-event", x)
}

/// The value of the cell `name` of shape `id`, read through its master.
fn read(s: &mut Session, id: u32, name: &str) -> Json {
    run(s, "sheet.cell", json!({ "page": 1, "id": id, "cell": name }))["value"].clone()
}

fn word(s: &mut Session, id: u32, row: &str) -> String {
    read(s, id, &format!("Prop.{row}")).as_str().unwrap_or_default().to_owned()
}

/// Whether the cell `name` of shape `id` holds true.
fn truth(s: &mut Session, id: u32, name: &str) -> bool {
    let value = read(s, id, name);
    let number = value.as_f64().or_else(|| value.as_str().and_then(|text| text.parse().ok()));
    value.as_bool().unwrap_or_else(|| number.is_some_and(|n: f64| n != 0.0))
}

/// What the general row and the row `typed` hold.
fn pair(s: &mut Session, id: u32, typed: &str) -> [String; 2] {
    [word(s, id, GENERAL), word(s, id, typed)]
}

/// Whether the `DataLinked` cell of the row is on.
fn linked(s: &mut Session, id: u32, row: &str) -> bool {
    truth(s, id, &format!("Prop.{row}.DataLinked"))
}

fn set_data(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({ "id": id, "row": row, "value": value }));
}

/// A data set of one column per `(heading, field name)`, so that a column goes to the row of that name.
fn columns_of(s: &mut Session, columns: &[(&str, &str)], rows: &[&[&str]]) -> u32 {
    let new = NewDataSet {
        name: "events".to_owned(),
        source: None,
        columns: columns.iter().map(|(heading, field)| Column::new(*heading, *field).of_type(ColumnType::String)).collect(),
        rows: rows.iter().map(|r| row_cells(r)).collect(),
        key: Key::RowOrder,
        time_refreshed: None,
    };
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

/// The value of a linked column and a refresh of it move both rows, and only the linked one is marked.
#[test]
fn a_refresh_of_a_linked_trigger_moves_both_rows_in_one_step() {
    let dir = Dir::new();
    let path = dir.write("events.csv", b"ID,TriggerOrResult\n1,Timer\n");
    let mut s = blank_session();
    let set = run(&mut s, "data.import", json!({ "kind": "csv", "path": path, "key": ["ID"] }))["set"].as_u64().unwrap();
    let set = u32::try_from(set).unwrap();
    let shape = event(&mut s, 2.0);
    link_row(&mut s, set, 1, &[shape]);
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Timer", "Timer"]);
    assert_eq!((linked(&mut s, shape, GENERAL), linked(&mut s, shape, INTERMEDIATE)), (true, false), "one row is linked");

    dir.write("events.csv", b"ID,TriggerOrResult\n1,Message\n");
    run(&mut s, "data.refresh", json!({}));
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Message", "Message"]);
    assert!(truth(&mut s, shape, "Actions.Message.Checked"), "the marker's row is Message");
    assert_eq!((linked(&mut s, shape, GENERAL), linked(&mut s, shape, INTERMEDIATE)), (true, false));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Timer", "Timer"], "one undo takes the refresh back");
}

/// A value the type lacks is written to the linked row, the paired row takes None, and the sentence is said once with a count.
#[test]
fn a_trigger_the_type_lacks_stays_in_the_linked_row_and_the_pair_takes_none() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let set = columns_of(&mut s, &[("Trigger", THROWING)], &[&["Timer"]]);
    let (a, b) = (event(&mut s, 2.0), event(&mut s, 5.0));
    for shape in [a, b] {
        set_data(&mut s, shape, "BpmnEventType", "Intermediate (Throwing)");
        set_data(&mut s, shape, GENERAL, "Message");
    }
    let answer = link_row(&mut s, set, 1, &[a, b]);
    assert_eq!(answer["notes"], json!([format!("{} (2 events)", no_trigger("Timer"))]));
    for shape in [a, b] {
        assert_eq!(pair(&mut s, shape, THROWING), ["None", "Timer"]);
        assert_eq!((linked(&mut s, shape, GENERAL), linked(&mut s, shape, THROWING)), (false, true));
    }
}

/// A GUARD on the paired row holds, and is counted as a guarded value that is left.
#[test]
fn a_guarded_paired_row_stays() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let set = columns_of(&mut s, &[("Trigger", GENERAL)], &[&["Timer"]]);
    let shape = event(&mut s, 2.0);
    run(&mut s, "sheet.set_cell", json!({ "id": shape, "cell": format!("Prop.{INTERMEDIATE}"), "formula": "GUARD(\"Signal\")" }));
    let answer = link_row(&mut s, set, 1, &[shape]);
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Timer", "Signal"]);
    assert_eq!(answer["notes"], json!(["1 guarded value is left"]));
}

/// Where both rows are linked, each to its own column, the row that the Shape Data window shows wins.
#[test]
fn of_two_linked_trigger_rows_the_one_the_window_shows_wins() {
    let mut s = blank_session();
    let set = columns_of(&mut s, &[("General", GENERAL), ("Shown", INTERMEDIATE)], &[&["Message", "Timer"]]);
    let shape = event(&mut s, 2.0);
    link_row(&mut s, set, 1, &[shape]);
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Timer", "Timer"]);
    assert!(linked(&mut s, shape, GENERAL) && linked(&mut s, shape, INTERMEDIATE));
}

/// A type that comes from linked data takes the trigger with it, or both rows take None.
#[test]
fn a_type_that_comes_from_linked_data_takes_the_trigger_with_it() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let set = columns_of(&mut s, &[("Kind", "BpmnEventType")], &[&["Intermediate (Throwing)"]]);
    let (message, timer) = (event(&mut s, 2.0), event(&mut s, 5.0));
    set_data(&mut s, message, GENERAL, "Message");
    set_data(&mut s, timer, GENERAL, "Timer");
    let answer = link_row(&mut s, set, 1, &[message]);
    assert_eq!(pair(&mut s, message, THROWING), ["Message", "Message"]);
    assert_eq!(answer.get("notes"), None);
    let answer = link_row(&mut s, set, 1, &[timer]);
    assert_eq!(pair(&mut s, timer, THROWING), ["None", "None"]);
    assert_eq!(answer["notes"], json!([no_trigger("Timer")]));
}

/// A type from linked data keeps the trigger that it takes away and gives it back. A trigger from linked data forgets the kept one.
#[test]
fn a_type_from_linked_data_gives_back_the_trigger_it_took_away_unless_a_linked_trigger_came_between() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let kinds = columns_of(&mut s, &[("Kind", "BpmnEventType")], &[&["Intermediate (Throwing)"], &["Intermediate"]]);
    let triggers = columns_of(&mut s, &[("Trigger", GENERAL)], &[&["Message"]]);
    let shape = event(&mut s, 2.0);
    let relink = |s: &mut Session, row: u32| run(s, "data.link", json!({ "set": kinds, "row": row, "shapes": [shape], "replace": true }));
    set_data(&mut s, shape, GENERAL, "Timer");
    relink(&mut s, 1);
    let answer = relink(&mut s, 2);
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Timer", "Timer"]);
    assert_eq!(answer["notes"], json!(["The trigger is Timer again."]));

    relink(&mut s, 1);
    link_row(&mut s, triggers, 1, &[shape]);
    let answer = relink(&mut s, 2);
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Message", "Message"]);
    assert_eq!(answer.get("notes"), None);
}

/// A Task that comes from linked data has no Event or Transaction border.
#[test]
fn a_task_that_comes_from_linked_data_gives_its_border_back() {
    let mut s = blank_session();
    let set = columns_of(&mut s, &[("Activity", "BpmnActivityType")], &[&["Task"]]);
    let shape = drop_bpmn(&mut s, "bpmn.sub-process", 2.0);
    run(&mut s, "shape.run_action", json!({ "id": shape, "row": "BoundaryEvent" }));
    run(&mut s, "shape.run_action", json!({ "id": shape, "row": "Transaction" }));
    link_row(&mut s, set, 1, &[shape]);
    assert_eq!(word(&mut s, shape, "BpmnActivityType"), "Task");
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Default");
    assert!(!truth(&mut s, shape, "Prop.BpmnIsATransaction"));
}
