//! The ticks of the BPMN menus are cells that follow the Shape Data (M11):
//! each menu row that says a kind has a `Checked` cell with a formula, so a file says the kind by its ticks too.

use super::activity::choose;
use super::figures::{EVENT_MASTERS, FILES, FLOW_MASTERS, KINDS, reopened};
use super::*;
use crate::stencil::flowchart_tests::Dir;

/// The menu rows of an activity, by what they say of it.
const LOOPS: &[&str] = &["NoLoop", "StandardLoop", "ParallelLoop", "SequentialLoop"];
const TASK_TYPES: &[&str] = &["NoTaskType", "Service", "Receive", "Send", "User", "Script", "InstantiatingReceive", "Manual", "BusinessRule"];
const BOUNDARIES: &[&str] = &["BoundaryDefault", "BoundaryEvent", "BoundaryCall"];
const ACTIVITY_KINDS: &[&str] = &["Task", "CollapsedSubProcess"];
/// The rows ticked each for itself.
const FLAGS: &[&str] = &["AdHoc", "Compensation", "Transaction", "Collapsed"];

const GATEWAY_TYPES: &[&str] = &[
    "ExclusiveData",
    "ExclusiveDataWithMarker",
    "ExclusiveEvent",
    "Inclusive",
    "Parallel",
    "Complex",
    "ExclusiveInstantiate",
    "ParallelInstantiate",
];

const EVENT_TYPES: &[&str] = &["Start", "StartNonInterrupting", "Intermediate", "IntermediateNonInterrupting", "IntermediateThrowing", "End"];

const TRIGGERS: &[&str] = &[
    "NoTriggerResult",
    "Message",
    "Timer",
    "Error",
    "Cancel",
    "Compensation",
    "Conditional",
    "Link",
    "Signal",
    "Terminate",
    "Multiple",
    "Escalation",
    "ParallelMultiple",
];

const FLOW_TYPES: &[&str] = &["SequenceFlow", "MessageFlow", "Association"];
const FLOW_CONDITIONS: &[&str] = &["ConditionNone", "ConditionExpression", "ConditionDefault"];
const FLOW_DIRECTIONS: &[&str] = &["DirectionNone", "DirectionOne", "DirectionBoth"];

const ACTIVITY: Groups = &[LOOPS, TASK_TYPES, BOUNDARIES, ACTIVITY_KINDS, FLAGS];
pub(super) const EVENT: Groups = &[EVENT_TYPES, TRIGGERS];
const FLOW: Groups = &[FLOW_TYPES, FLOW_CONDITIONS, FLOW_DIRECTIONS];

/// Each master whose menu says a kind: its rows that do, and the ones M11 gives as checked on a dropped shape. The Call Activity and the Data Association are DiaCraft's own, a Sub-Process that
/// calls and an Association that points one way.
const MASTERS: [(&str, Groups, &[&str]); 12] = [
    ("bpmn.task", ACTIVITY, &["NoLoop", "NoTaskType", "BoundaryDefault", "Task"]),
    ("bpmn.gateway", &[GATEWAY_TYPES], &["ExclusiveData"]),
    ("bpmn.start-event", EVENT, &["Start", "NoTriggerResult"]),
    ("bpmn.end-event", EVENT, &["End", "NoTriggerResult"]),
    ("bpmn.intermediate-event", EVENT, &["Intermediate", "NoTriggerResult"]),
    ("bpmn.sub-process", ACTIVITY, &["NoLoop", "BoundaryDefault", "CollapsedSubProcess", "Collapsed"]),
    ("bpmn.expanded-sub-process", ACTIVITY, &["NoLoop", "BoundaryDefault"]),
    ("bpmn.call-activity", ACTIVITY, &["NoLoop", "BoundaryCall", "CollapsedSubProcess", "Collapsed"]),
    ("bpmn.sequence-flow", FLOW, &["SequenceFlow", "ConditionNone", "DirectionOne"]),
    ("bpmn.message-flow", FLOW, &["MessageFlow", "ConditionNone", "DirectionOne"]),
    ("bpmn.association", FLOW, &["Association", "ConditionNone", "DirectionNone"]),
    ("bpmn.data-association", FLOW, &["Association", "ConditionNone", "DirectionOne"]),
];

/// The groups of a menu, whose rows are ticked one at a time.
type Groups = &'static [&'static [&'static str]];

/// The `Checked` cell of a menu row as the ShapeSheet reads it: its formula, and whether it is true.
fn tick(s: &mut Session, id: u32, row: &str) -> (String, bool) {
    let page = first_page(s);
    let cell = run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": format!("Actions.{row}.Checked") }));
    let truth = cell["value"].as_bool().unwrap_or_else(|| {
        let number = cell["value"].as_f64().or_else(|| cell["value"].as_str().and_then(|text| text.parse().ok()));
        number.is_some_and(|n| n != 0.0)
    });
    (cell["formula"].as_str().unwrap_or_default().to_owned(), truth)
}

/// The rows of `groups` whose cell is true, in the groups' order.
fn ticked(s: &mut Session, id: u32, groups: &[&[&'static str]]) -> Vec<&'static str> {
    groups.concat().into_iter().filter(|row| tick(s, id, row).1).collect()
}

/// And M11: on a dropped shape each row that says a kind has a tick that is a formula of the shape's own Shape Data, and the ticks that are true are the specification's.
#[test]
fn each_row_that_says_a_kind_has_a_tick_that_is_a_formula_of_the_shape_data() {
    for (master, groups, on) in MASTERS {
        let (mut s, shape) = one(master);
        let bare: Vec<&str> = groups.concat().into_iter().filter(|row| !tick(&mut s, shape, row).0.contains("Prop.Bpmn")).collect();
        assert_eq!(bare, Vec::<&str>::new(), "{master}: rows with no tick of their own");
        assert_eq!(ticked(&mut s, shape, groups), on, "{master}: what a dropped one ticks");
    }
}

/// Whether the menu of `master` shows the item `row` of `group`: a sub-process has no task type, a Task has no boundary but Call, and an Expanded Sub-Process does not convert.
fn is_shown(master: &str, group: &[&str], row: &str) -> bool {
    match master {
        "bpmn.task" => group != BOUNDARIES || row == "BoundaryCall",
        "bpmn.expanded-sub-process" => group != TASK_TYPES && group != ACTIVITY_KINDS,
        _ => group != TASK_TYPES,
    }
}

/// Each item of a menu, chosen, is the one ticked of its group. The formula stays the master's: the choice writes the Shape Data and no tick. The triggers go by the type of event, and
/// [`a_converted_event_ticks_its_type_and_its_trigger`] has them.
#[test]
fn choosing_an_item_ticks_it_alone_in_its_group_and_writes_no_tick() {
    for (master, groups, _) in MASTERS {
        let (mut s, shape) = one(master);
        let before: Vec<String> = groups.concat().iter().map(|row| tick(&mut s, shape, row).0).collect();
        for &group in groups.iter().filter(|group| **group != FLAGS && **group != TRIGGERS) {
            // Only a sequence flow has a condition, and only an association a direction.
            if group == FLOW_CONDITIONS {
                choose(&mut s, shape, "SequenceFlow");
            } else if group == FLOW_DIRECTIONS {
                choose(&mut s, shape, "Association");
            }
            for &row in group.iter().filter(|row| is_shown(master, group, row)) {
                choose(&mut s, shape, row);
                assert_eq!(ticked(&mut s, shape, &[group]), [row], "{master}: {row}");
            }
        }
        let after: Vec<String> = groups.concat().iter().map(|row| tick(&mut s, shape, row).0).collect();
        assert_eq!(after, before, "{master}: the formulas");
    }
}

/// The reading of the specification: the type chosen in the Shape Data window moves the tick of the Event Type menu.
#[test]
fn an_event_type_set_in_the_shape_data_moves_the_tick() {
    let (mut s, shape) = one("bpmn.start-event");
    let before = (tick(&mut s, shape, "Start"), tick(&mut s, shape, "End"));
    assert_eq!((before.0.1, before.1.1), (true, false));
    set_data(&mut s, shape, "BpmnEventType", json!("End"));
    let after = (tick(&mut s, shape, "Start"), tick(&mut s, shape, "End"));
    assert_eq!((after.0.1, after.1.1), (false, true));
    assert_eq!((after.0.0, after.1.0), (before.0.0, before.1.0), "the formulas stay as they were");
}

/// A Start Event made an End event and given Terminate, which the general list of a Start Event has not, is ticked Terminate. A tick by the item's place in that list could never be true.
#[test]
fn a_start_event_made_an_end_event_with_terminate_is_ticked_terminate() {
    let (mut s, shape) = one("bpmn.start-event");
    let list = run(&mut s, "shapedata.list", json!({ "id": shape, "hidden": true }));
    let general = list["fields"].as_array().unwrap().iter().find(|field| field["row"] == "BpmnTriggerOrResult").unwrap();
    assert!(!general["items"].as_array().unwrap().iter().any(|item| item == "Terminate"), "the case needs a list without Terminate");
    choose(&mut s, shape, "End");
    choose(&mut s, shape, "Terminate");
    assert_eq!(ticked(&mut s, shape, EVENT), ["End", "Terminate"]);
}

/// Each trigger that each type of event allows is the one ticked, on all three event masters, whatever list the master's rows hold.
#[test]
fn a_converted_event_ticks_its_type_and_its_trigger() {
    for master in EVENT_MASTERS {
        let (mut s, shape) = one(master);
        for kind in &KINDS {
            choose(&mut s, shape, kind.row);
            for (row, _) in kind.triggers {
                choose(&mut s, shape, row);
                assert_eq!(ticked(&mut s, shape, EVENT), [kind.row, *row], "{master} set to {} with {row}", kind.word);
            }
        }
    }
}

/// A task set to Collapsed Sub-Process keeps the word of its task type and is ticked as none, for a sub-process has no task type. Set back it is ticked again.
#[test]
fn a_task_made_a_sub_process_is_ticked_no_task_type_until_it_is_a_task_again() {
    let (mut s, shape) = one("bpmn.task");
    choose(&mut s, shape, "Script");
    assert_eq!(ticked(&mut s, shape, &[TASK_TYPES]), ["Script"]);
    choose(&mut s, shape, "CollapsedSubProcess");
    assert_eq!(ticked(&mut s, shape, &[TASK_TYPES, ACTIVITY_KINDS, FLAGS]), ["CollapsedSubProcess", "Collapsed"]);
    choose(&mut s, shape, "Task");
    assert_eq!(ticked(&mut s, shape, &[TASK_TYPES, ACTIVITY_KINDS, FLAGS]), ["Script", "Task"]);
}

/// A word that is no item of the list (a file may hold any) is ticked nowhere.
#[test]
fn a_word_that_is_no_kind_ticks_nothing() {
    let (mut s, shape) = one("bpmn.start-event");
    for row in ["BpmnEventType", "BpmnTriggerOrResult"] {
        run(&mut s, "sheet.set_cell", json!({ "id": shape, "cell": format!("Prop.{row}"), "formula": "\"Orbit\"" }));
    }
    assert_eq!(ticked(&mut s, shape, EVENT), Vec::<&str>::new());
}

/// The ticks are cells of the file: they are the same in a drawing saved and opened again, and still follow the Shape Data there.
#[test]
fn the_ticks_are_kept_by_a_save_and_go_on_following() {
    let dir = Dir::new();
    for name in FILES {
        let (mut s, shape) = one("bpmn.start-event");
        choose(&mut s, shape, "End");
        choose(&mut s, shape, "Terminate");
        let formulas = |s: &mut Session, shape: u32| EVENT.concat().iter().map(|row| tick(s, shape, row).0).collect::<Vec<_>>();
        let before = formulas(&mut s, shape);
        let (mut again, shape) = reopened(&mut s, &dir, name);
        assert_eq!(ticked(&mut again, shape, EVENT), ["End", "Terminate"], "{name}");
        assert_eq!(formulas(&mut again, shape), before, "{name}: the formulas");
        choose(&mut again, shape, "Error");
        assert_eq!(ticked(&mut again, shape, EVENT), ["End", "Error"], "{name}: chosen after the reopen");

        let (mut s, shape) = one(FLOW_MASTERS[0]);
        choose(&mut s, shape, "ConditionExpression");
        let (mut again, shape) = reopened(&mut s, &dir, name);
        assert_eq!(ticked(&mut again, shape, FLOW), ["SequenceFlow", "ConditionExpression", "DirectionOne"], "{name}: a flow");
    }
}
