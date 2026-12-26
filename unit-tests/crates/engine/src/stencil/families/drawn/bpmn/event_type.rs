//! A change of an event's type keeps its trigger or says why not (vectors), Call works both ways and a Task Type item writes the task type
//! alone, and Activity Type > Task gives a Task its border back.

use super::activity::choose;
use super::*;
use crate::stencil::flowchart_tests::Dir;

const GENERAL: &str = "BpmnTriggerOrResult";
const INTERMEDIATE: &str = "BpmnTriggerOrResult_Intermediate";
const THROWING: &str = "BpmnTriggerOrResult_End_Throwing";

/// The three ways a Collapsed Sub-Process gets a border that a Task has not.
const BORDERS: [Border; 3] = [
    ("Boundary > Event", None, Some("BoundaryEvent")),
    ("Boundary > Transaction", Some(("BpmnBoundaryType", "Transaction")), None),
    ("Transaction", None, Some("Transaction")),
];

/// A border a Task has not: its name, the Shape Data value that draws it, the menu item that does.
type Border = (&'static str, Option<(&'static str, &'static str)>, Option<&'static str>);

/// The sentence that says a type of event lacks the trigger `name`.
pub(super) fn no_trigger(name: &str) -> String {
    format!("This type of event has no {name} trigger. The trigger is now None.")
}

fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    let page = first_page(s);
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": name }))
}

pub(super) fn word(s: &mut Session, id: u32, row: &str) -> String {
    cell(s, id, &format!("Prop.{row}"))["value"].as_str().unwrap_or_default().to_owned()
}

pub(super) fn formula(s: &mut Session, id: u32, row: &str) -> String {
    cell(s, id, &format!("Prop.{row}"))["formula"].as_str().unwrap_or_default().to_owned()
}

/// Whether a cell of a shape holds true.
fn truth(s: &mut Session, id: u32, name: &str) -> bool {
    let value = cell(s, id, name)["value"].clone();
    let number = value.as_f64().or_else(|| value.as_str().and_then(|text| text.parse().ok()));
    value.as_bool().unwrap_or_else(|| number.is_some_and(|n| n != 0.0))
}

/// What the general row and the row `typed` hold.
fn pair(s: &mut Session, id: u32, typed: &str) -> [String; 2] {
    [word(s, id, GENERAL), word(s, id, typed)]
}

/// The words of `notes`, none for an answer that has no such key.
pub(super) fn notes(answer: &Value) -> Vec<String> {
    answer["notes"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

pub(super) fn write_cell(s: &mut Session, id: u32, row: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({ "id": id, "cell": format!("Prop.{row}"), "formula": formula }));
}

pub(super) fn undo(s: &mut Session) {
    run(s, "edit.undo", json!({}));
}

/// The name of the step that Undo takes back.
pub(super) fn step_name(s: &Session) -> String {
    s.history().and_then(|history| history.next_undo_label()).unwrap_or_default().to_owned()
}

pub(super) fn steps(s: &Session) -> usize {
    s.history().map_or(0, |history| history.undo_len())
}

/// An Intermediate Event with the trigger of the menu row `row`.
pub(super) fn triggered(row: &str) -> (Session, u32) {
    let (mut s, shape) = one("bpmn.intermediate-event");
    choose(&mut s, shape, row);
    (s, shape)
}

/// A dropped Intermediate Event set to throw, with the trigger of the menu row `row` if any.
fn thrown(row: Option<&str>) -> Rendered {
    let (mut s, shape) = one("bpmn.intermediate-event");
    choose(&mut s, shape, "IntermediateThrowing");
    if let Some(row) = row {
        choose(&mut s, shape, row);
    }
    picture(&s)
}

#[test]
fn a_type_that_lacks_the_trigger_takes_none_in_both_rows_and_says_so_in_one_step() {
    let (mut s, shape) = triggered("Timer");
    let timer = picture(&s);
    let answer = choose(&mut s, shape, "IntermediateThrowing");
    assert_eq!(notes(&answer), [no_trigger("Timer")]);
    assert_eq!(word(&mut s, shape, "BpmnEventType"), "Intermediate (Throwing)");
    assert_eq!(pair(&mut s, shape, THROWING), ["None", "None"]);
    assert_eq!(word(&mut s, shape, INTERMEDIATE), "None", "every trigger row agrees");
    assert_eq!(difference(&thrown(None), &picture(&s)), None, "no marker");
    assert_eq!(step_name(&s), "Shape Action");
    undo(&mut s);
    assert_eq!(word(&mut s, shape, "BpmnEventType"), "Intermediate");
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Timer", "Timer"], "one undo brings both back");
    assert_eq!(difference(&timer, &picture(&s)), None);
}

#[test]
fn a_type_that_has_the_trigger_keeps_it_in_the_row_of_the_new_type() {
    let (mut s, shape) = triggered("Message");
    let answer = choose(&mut s, shape, "IntermediateThrowing");
    assert_eq!(notes(&answer), Vec::<String>::new());
    assert_eq!(pair(&mut s, shape, THROWING), ["Message", "Message"]);
    assert_eq!(difference(&thrown(Some("Message")), &picture(&s)), None, "the filled envelope");
    assert!(difference(&thrown(None), &picture(&s)).is_some(), "a marker is drawn");
}

/// In the Shape Data window: the same, in the step Shape Data.
#[test]
fn a_type_chosen_in_the_shape_data_does_the_same_in_the_step_shape_data() {
    let (mut s, shape) = triggered("Timer");
    let answer = run(&mut s, "shapedata.set", json!({ "id": shape, "row": "BpmnEventType", "value": "Intermediate (Throwing)" }));
    assert_eq!(notes(&answer), [no_trigger("Timer")]);
    assert_eq!(pair(&mut s, shape, THROWING), ["None", "None"]);
    assert_eq!(step_name(&s), "Shape Data");
    undo(&mut s);
    assert_eq!(word(&mut s, shape, "BpmnEventType"), "Intermediate");
    assert_eq!(pair(&mut s, shape, INTERMEDIATE), ["Timer", "Timer"]);

    let (mut s, shape) = triggered("Message");
    let answer = run(&mut s, "shapedata.set", json!({ "id": shape, "row": "BpmnEventType", "value": "Intermediate (Throwing)" }));
    assert_eq!(notes(&answer), Vec::<String>::new());
    assert_eq!(pair(&mut s, shape, THROWING), ["Message", "Message"]);
}

/// A trigger given with the type wins where the new type has it, and is None with the sentence where it has not.
#[test]
fn a_trigger_given_with_the_type_wins_where_the_type_has_it() {
    let (mut s, shape) = triggered("Message");
    let kind = json!({ "row": "BpmnEventType", "value": "Intermediate (Throwing)" });
    let allowed = json!({ "id": shape, "values": [kind, { "row": GENERAL, "value": "Signal" }] });
    let answer = run(&mut s, "shapedata.set", allowed);
    assert_eq!(notes(&answer), Vec::<String>::new());
    assert_eq!(pair(&mut s, shape, THROWING), ["Signal", "Signal"]);

    let (mut s, shape) = triggered("Message");
    let refused = json!({ "id": shape, "values": [kind, { "row": GENERAL, "value": "Timer" }] });
    let answer = run(&mut s, "shapedata.set", refused);
    assert_eq!(notes(&answer), [no_trigger("Timer")]);
    assert_eq!(word(&mut s, shape, "BpmnEventType"), "Intermediate (Throwing)");
    assert_eq!(pair(&mut s, shape, THROWING), ["None", "None"]);
}

/// A file's own link between the two rows does the work, and keeps its formula.
#[test]
fn a_row_that_follows_the_other_keeps_its_formula_through_a_change_of_type() {
    let (mut s, shape) = triggered("Timer");
    write_cell(&mut s, shape, THROWING, "Prop.BpmnTriggerOrResult");
    let answer = choose(&mut s, shape, "IntermediateThrowing");
    assert_eq!(notes(&answer), [no_trigger("Timer")]);
    assert_eq!(formula(&mut s, shape, THROWING), "Prop.BpmnTriggerOrResult");
    assert_eq!(pair(&mut s, shape, THROWING), ["None", "None"]);

    let (mut s, shape) = triggered("Message");
    let typed = "Prop.BpmnTriggerOrResult_End_Throwing";
    write_cell(&mut s, shape, GENERAL, typed);
    choose(&mut s, shape, "IntermediateThrowing");
    assert_eq!(formula(&mut s, shape, GENERAL), typed);
}

/// A GUARD of a file holds its row; a row the shape lacks is not made. The type changes all the same.
#[test]
fn a_guarded_row_stays_and_a_missing_row_is_not_made() {
    let (mut s, shape) = triggered("Timer");
    write_cell(&mut s, shape, GENERAL, "GUARD(\"Timer\")");
    let answer = choose(&mut s, shape, "IntermediateThrowing");
    assert_eq!(notes(&answer), [no_trigger("Timer")]);
    assert_eq!(word(&mut s, shape, "BpmnEventType"), "Intermediate (Throwing)");
    assert_eq!((word(&mut s, shape, GENERAL), formula(&mut s, shape, GENERAL)), ("Timer".to_owned(), "GUARD(\"Timer\")".to_owned()));

    let (mut s, shape) = triggered("Timer");
    let page = first_page(&s);
    run(&mut s, "sheet.delete_row", json!({ "id": shape, "page": page, "section": "Property", "row": THROWING }));
    let answer = choose(&mut s, shape, "IntermediateThrowing");
    assert_eq!(notes(&answer), [no_trigger("Timer")]);
    assert_eq!(word(&mut s, shape, GENERAL), "None");
    let listed = run(&mut s, "shapedata.list", json!({ "id": shape, "hidden": true }));
    assert!(listed["fields"].as_array().unwrap().iter().all(|field| field["row"] != THROWING), "no row is made");
}

/// On a sub-process Call stays the choice it is.
#[test]
fn call_on_a_task_is_taken_back_by_choosing_it_again() {
    let (mut s, shape) = one("bpmn.task");
    let plain = picture(&s);
    choose(&mut s, shape, "BoundaryCall");
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Call");
    assert!(difference(&plain, &picture(&s)).is_some(), "a thick border");
    choose(&mut s, shape, "BoundaryCall");
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Default");
    assert_eq!(difference(&plain, &picture(&s)), None, "the plain border");
    assert_eq!((truth(&mut s, shape, "Actions.BoundaryCall.Checked"), truth(&mut s, shape, "Actions.BoundaryDefault.Checked")), (false, true));
    undo(&mut s);
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Call", "two steps");
    undo(&mut s);
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Default");

    let (mut s, shape) = one("bpmn.sub-process");
    choose(&mut s, shape, "Transaction");
    choose(&mut s, shape, "BoundaryCall");
    let again = choose(&mut s, shape, "BoundaryCall");
    assert_eq!(again["changed"], false);
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Call");
    assert!(truth(&mut s, shape, "Prop.BpmnIsATransaction"));
}

/// A Task Type item writes the task type only. The row `BpmnInstantiate` stays as it is, and the kind alone says that the task instantiates.
#[test]
fn a_task_type_item_leaves_the_instantiate_row_alone() {
    let (mut s, shape) = one("bpmn.task");
    let before = steps(&s);
    let answer = choose(&mut s, shape, "InstantiatingReceive");
    assert_eq!(word(&mut s, shape, "BpmnTaskType"), "Instantiating Receive");
    assert!(!truth(&mut s, shape, "Prop.BpmnInstantiate"), "the item on a new Task");
    assert_eq!((notes(&answer), steps(&s)), (Vec::<String>::new(), before + 1));
    choose(&mut s, shape, "Service");
    assert!(!truth(&mut s, shape, "Prop.BpmnInstantiate"), "Service after it");

    set_data(&mut s, shape, "BpmnInstantiate", json!(true));
    for row in ["NoTaskType", "Service", "Receive", "Send", "Script", "Manual", "BusinessRule", "User", "InstantiatingReceive"] {
        choose(&mut s, shape, row);
        assert!(truth(&mut s, shape, "Prop.BpmnInstantiate"), "{row}: a value that a person gave stays");
    }

    let page = first_page(&s);
    run(&mut s, "sheet.delete_row", json!({ "id": shape, "page": page, "section": "Property", "row": "BpmnInstantiate" }));
    choose(&mut s, shape, "Service");
    choose(&mut s, shape, "InstantiatingReceive");
    let listed = run(&mut s, "shapedata.list", json!({ "id": shape, "hidden": true }));
    assert!(listed["fields"].as_array().unwrap().iter().all(|field| field["row"] != "BpmnInstantiate"), "no row is made");
}

/// The kind alone says that an Instantiating Receive task starts a process, in the simulation and in a BPMN file, whatever its row holds.
#[test]
fn an_instantiating_receive_with_its_row_false_starts_a_process_in_the_simulation_and_in_a_bpmn_file() {
    let (mut s, shape) = one("bpmn.task");
    choose(&mut s, shape, "InstantiatingReceive");
    assert!(!truth(&mut s, shape, "Prop.BpmnInstantiate"));
    let checked = run(&mut s, "simulation.check", json!({}));
    let findings = checked["findings"].as_array().unwrap();
    assert!(findings.iter().all(|finding| finding["kind"] != "no_start"), "{checked}");

    let dir = Dir::new();
    let path = dir.path("receive.bpmn");
    run(&mut s, "file.export", json!({ "path": path }));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("receiveTask") && text.contains("instantiate=\"true\""), "{text}");
    let mut again = Session::new();
    run(&mut again, "file.open", json!({ "path": path }));
    let id = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    assert_eq!(word(&mut again, id, "BpmnTaskType"), "Instantiating Receive");
}

/// A dropped Sub-Process with the border of `case`.
fn bordered((_, data, item): Border) -> (Session, u32) {
    let (mut s, shape) = one("bpmn.sub-process");
    if let Some((row, value)) = data {
        set_data(&mut s, shape, row, json!(value));
    }
    if let Some(item) = item {
        choose(&mut s, shape, item);
    }
    (s, shape)
}

/// The conversion to Task sets the boundary back to Default, and the transaction with it, in the one step.
#[test]
fn activity_type_task_takes_the_event_or_transaction_border_away() {
    let (mut plain, other) = one("bpmn.sub-process");
    choose(&mut plain, other, "Task");
    for case in BORDERS {
        let (mut s, shape) = bordered(case);
        let border = picture(&s);
        let before = steps(&s);
        choose(&mut s, shape, "Task");
        assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Default", "{}", case.0);
        assert!(!truth(&mut s, shape, "Prop.BpmnIsATransaction"), "{}", case.0);
        assert_eq!(difference(&picture(&plain), &picture(&s)), None, "{}: one solid outline", case.0);
        assert_eq!(steps(&s), before + 1, "{}", case.0);
        undo(&mut s);
        assert_eq!(difference(&border, &picture(&s)), None, "{}: one undo brings it back", case.0);
    }
}

/// Call is on both lists and stays; a row a file guards stays and the conversion goes on; a Task turned into a sub-process keeps its row.
#[test]
fn a_call_and_a_guarded_boundary_stay_through_the_conversion_to_task() {
    let (mut s, shape) = one("bpmn.sub-process");
    choose(&mut s, shape, "BoundaryCall");
    choose(&mut s, shape, "Task");
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Call");
    choose(&mut s, shape, "CollapsedSubProcess");
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Call");

    let (mut s, shape) = one("bpmn.sub-process");
    choose(&mut s, shape, "Transaction");
    write_cell(&mut s, shape, "BpmnBoundaryType", "GUARD(\"Event\")");
    choose(&mut s, shape, "Task");
    assert_eq!(word(&mut s, shape, "BpmnActivityType"), "Task", "the conversion goes on");
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Event", "the guarded row stays");
    assert!(!truth(&mut s, shape, "Prop.BpmnIsATransaction"));
}

/// The same through `shapedata.set` of the activity type.
#[test]
fn an_activity_type_of_task_set_in_the_shape_data_takes_the_border_away() {
    let (mut s, shape) = one("bpmn.sub-process");
    choose(&mut s, shape, "BoundaryEvent");
    choose(&mut s, shape, "Transaction");
    let before = steps(&s);
    set_data(&mut s, shape, "BpmnActivityType", json!("Task"));
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Default");
    assert!(!truth(&mut s, shape, "Prop.BpmnIsATransaction"));
    assert_eq!((steps(&s), step_name(&s)), (before + 1, "Shape Data".to_owned()));
    set_data(&mut s, shape, "BpmnActivityType", json!("Sub-Process"));
    assert_eq!(word(&mut s, shape, "BpmnBoundaryType"), "Default", "the conversion back writes no border");
}
