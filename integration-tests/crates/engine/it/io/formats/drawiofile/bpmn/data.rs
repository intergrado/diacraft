//! The words of draw.io's BPMN palette open in the Shape Data of the master the shape is drawn as, and a `.drawio` save says them again from it.

use diacraft_doc::{CellAddr, CellName, Document, Owner, Resolver, Shape, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::io::formats::drawiofile::drawio_library::{file_of, is_instance_of, lab, named, opened, saved};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::run;

/// The keys of a BPMN shape's style that a save says again.
const KEYS: [&str; 13] = [
    "outline",
    "symbol",
    "bpmnShapeType",
    "taskMarker",
    "gwType",
    "isLoopSub",
    "isLoopStandard",
    "isLoopMultiParallel",
    "isLoopMultiSeq",
    "isLoopComp",
    "isAdHoc",
    "bpmnTransferType",
    "isCollection",
];

const EVENTS: &[Case] = &[
    ("event;outline=standard;symbol=general;", "bpmn.start-event", &[("BpmnEventType", "Start"), ("BpmnTriggerOrResult", "None")]),
    ("event;outline=eventInt;symbol=message;", "bpmn.start-event", &[("BpmnEventType", "Start"), ("BpmnTriggerOrResult", "Message")]),
    (
        "event;outline=eventNonint;symbol=timer;",
        "bpmn.start-event",
        &[("BpmnEventType", "Start (Non-Interrupting)"), ("BpmnTriggerOrResult", "Timer"), ("BpmnTriggerOrResult_Start", "Timer")],
    ),
    (
        "event;outline=catching;symbol=timer;",
        "bpmn.intermediate-event",
        &[("BpmnEventType", "Intermediate"), ("BpmnTriggerOrResult", "Timer"), ("BpmnTriggerOrResult_Intermediate", "Timer")],
    ),
    (
        "event;outline=boundInt;symbol=escalation;",
        "bpmn.intermediate-event",
        &[("BpmnEventType", "Intermediate"), ("BpmnTriggerOrResult", "Escalation")],
    ),
    (
        "event;outline=boundNonint;symbol=signal;",
        "bpmn.intermediate-event",
        &[("BpmnEventType", "Intermediate (Non-Interrupting)"), ("BpmnTriggerOrResult", "Signal")],
    ),
    (
        "event;outline=throwing;symbol=compensation;",
        "bpmn.intermediate-event",
        &[
            ("BpmnEventType", "Intermediate (Throwing)"),
            ("BpmnTriggerOrResult", "Compensation"),
            ("BpmnTriggerOrResult_End_Throwing", "Compensation"),
        ],
    ),
    ("event;outline=catching;symbol=conditional;", "bpmn.intermediate-event", &[("BpmnTriggerOrResult", "Conditional")]),
    ("event;outline=catching;symbol=link;", "bpmn.intermediate-event", &[("BpmnTriggerOrResult", "Link")]),
    ("event;outline=catching;symbol=multiple;", "bpmn.intermediate-event", &[("BpmnTriggerOrResult", "Multiple")]),
    ("event;outline=catching;symbol=parallelMultiple;", "bpmn.intermediate-event", &[("BpmnTriggerOrResult", "Parallel Multiple")]),
    ("event;outline=catching;symbol=cancel;", "bpmn.intermediate-event", &[("BpmnTriggerOrResult", "Cancel")]),
    ("event;outline=end;symbol=terminate2;", "bpmn.end-event", &[("BpmnEventType", "End"), ("BpmnTriggerOrResult", "None")]),
    (
        "event;outline=end;symbol=terminate;",
        "bpmn.end-event",
        &[("BpmnEventType", "End"), ("BpmnTriggerOrResult", "Terminate"), ("BpmnTriggerOrResult_End", "Terminate")],
    ),
    ("event;outline=end;symbol=error;", "bpmn.end-event", &[("BpmnTriggerOrResult", "Error")]),
    ("shape;outline=catching;symbol=message;", "bpmn.intermediate-event", &[("BpmnTriggerOrResult", "Message")]),
];

const ACTIVITIES: &[Case] = &[
    ("task2;taskMarker=abstract;", "bpmn.task", &[("BpmnTaskType", "Abstract")]),
    ("task2;taskMarker=service;", "bpmn.task", &[("BpmnTaskType", "Service")]),
    ("task2;taskMarker=send;", "bpmn.task", &[("BpmnTaskType", "Send")]),
    ("task2;taskMarker=receive;", "bpmn.task", &[("BpmnTaskType", "Receive")]),
    ("task;taskMarker=user;", "bpmn.task", &[("BpmnTaskType", "User")]),
    ("task2;taskMarker=manual;", "bpmn.task", &[("BpmnTaskType", "Manual")]),
    ("task2;taskMarker=script;", "bpmn.task", &[("BpmnTaskType", "Script")]),
    ("task2;taskMarker=businessRule;", "bpmn.task", &[("BpmnTaskType", "Business Rule")]),
    ("task2;isLoopSub=1;", "bpmn.task", &[("BpmnActivityType", "Sub-Process"), ("BpmnIsCollapsed", "1")]),
    ("task2;isLoopStandard=1;", "bpmn.task", &[("BpmnLoopType", "Standard")]),
    ("task2;isLoopMultiParallel=1;", "bpmn.task", &[("BpmnLoopType", "Parallel MultiInstance")]),
    ("task2;isLoopMultiSeq=1;", "bpmn.task", &[("BpmnLoopType", "Sequential MultiInstance")]),
    ("task2;isLoopComp=1;", "bpmn.task", &[("BpmnIsForCompensation", "1")]),
    ("task2;isAdHoc=1;", "bpmn.task", &[("BpmnAdHoc", "1")]),
    (
        "task2;taskMarker=abstract;bpmnShapeType=transaction;isLoopSub=1;",
        "bpmn.sub-process",
        &[("BpmnIsATransaction", "1"), ("BpmnBoundaryType", "Transaction"), ("BpmnActivityType", "Sub-Process")],
    ),
    (
        "task;bpmnShapeType=transaction;isLoopSub=1;isLoopStandard=1;",
        "bpmn.sub-process",
        &[("BpmnIsATransaction", "1"), ("BpmnLoopType", "Standard")],
    ),
    ("task2;bpmnShapeType=subprocess;outline=eventInt;symbol=message;", "bpmn.sub-process", &[("BpmnBoundaryType", "Event")]),
    ("task2;bpmnShapeType=subprocess;isLoopComp=1;", "bpmn.sub-process", &[("BpmnIsForCompensation", "1")]),
];

const GATEWAYS_AND_DATA: &[Case] = &[
    ("gateway2;outline=none;symbol=none;", "bpmn.gateway", &[("BpmnGatewayType", "Exclusive"), ("BpmnMarkerVisible", "0")]),
    ("gateway2;outline=none;symbol=none;gwType=exclusive;", "bpmn.gateway", &[("BpmnGatewayType", "Exclusive"), ("BpmnMarkerVisible", "1")]),
    ("gateway2;outline=none;symbol=none;gwType=parallel;", "bpmn.gateway", &[("BpmnGatewayType", "Parallel")]),
    ("gateway2;outline=none;symbol=none;gwType=complex;", "bpmn.gateway", &[("BpmnGatewayType", "Complex")]),
    ("gateway2;outline=end;symbol=general;", "bpmn.gateway", &[("BpmnGatewayType", "Inclusive")]),
    ("gateway2;outline=catching;symbol=multiple;", "bpmn.gateway", &[("BpmnGatewayType", "Exclusive"), ("BpmnExclusiveType", "Event")]),
    ("gateway2;outline=standard;symbol=multiple;", "bpmn.gateway", &[("BpmnGatewayType", "Exclusive Event (Instantiate)")]),
    ("gateway2;outline=standard;symbol=star;", "bpmn.gateway", &[("BpmnGatewayType", "Exclusive Event (Instantiate)")]),
    ("gateway2;outline=standard;symbol=parallelMultiple;", "bpmn.gateway", &[("BpmnGatewayType", "Parallel Event (Instantiate)")]),
    ("data;bpmnTransferType=none;", "bpmn.data-object", &[("BpmnDataRole", "None")]),
    ("data;bpmnTransferType=input;", "bpmn.data-object", &[("BpmnDataRole", "Input")]),
    ("data2;bpmnTransferType=output;", "bpmn.data-object", &[("BpmnDataRole", "Output")]),
    ("data;isCollection=1;", "bpmn.data-object", &[("BpmnCollection", "1")]),
];

/// A style after `shape=mxgraph.bpmn.`, the master it opens as, and the values of the rows of Shape Data it gives the instance.
type Case = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

/// A file with a cell for each of `styles`, the texts after `shape=mxgraph.bpmn.`, side by side.
fn file_with(styles: &[&str]) -> Vec<u8> {
    let cells: String = styles
        .iter()
        .enumerate()
        .map(|(i, style)| {
            let x = f64::from(u32::try_from(i).unwrap()) * 150.0;
            lab(&format!("c{i}"), &format!("shape=mxgraph.bpmn.{style}"), "", x, 100.0, 100.0, 80.0)
        })
        .collect();
    file_of(&cells)
}

/// The values the style `text` (after `shape=mxgraph.bpmn.`) has for [`KEYS`], in their order.
fn words_of_style(text: &str) -> Vec<(&'static str, String)> {
    let held = |key: &str| text.split(';').filter_map(|pair| pair.split_once('=')).find(|(name, _)| *name == key).map(|(_, value)| value.to_owned());
    KEYS.into_iter().filter_map(|key| held(key).map(|value| (key, value))).collect()
}

/// The values the cell of the shape `id` has for [`KEYS`], in their order.
fn words(xml: &str, id: u32) -> Vec<(&'static str, String)> {
    KEYS.into_iter().filter_map(|key| key_of(xml, &format!("s{id}"), key).map(|value| (key, value))).collect()
}

/// The value the Shape Data window holds of each of the rows of the shape `id`; a truth value is `1` or `0`, and a row the shape lacks is `-`.
fn held(s: &mut Session, id: u32, rows: &[(&str, &str)]) -> Vec<(String, String)> {
    let listed = run(s, "shapedata.list", json!({"id": id, "hidden": true}));
    let fields = listed["fields"].as_array().unwrap();
    rows.iter()
        .map(|(row, _)| {
            let value = fields.iter().find(|field| field["row"] == *row).map_or(Json::Null, |field| field["value"].clone());
            let value = match value.as_str() {
                Some("TRUE") => "1".to_owned(),
                Some("FALSE") => "0".to_owned(),
                Some(text) => text.to_owned(),
                None => match &value {
                    Json::Bool(on) => u8::from(*on).to_string(),
                    Json::Null => "-".to_owned(),
                    other => other.to_string(),
                },
            };
            ((*row).to_owned(), value)
        })
        .collect()
}

fn owned(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(row, value)| ((*row).to_owned(), (*value).to_owned())).collect()
}

/// Holds every case to open as its master with its rows, and to save its words and no data; then the saved file to open the same, and save the same.
fn hold(cases: &[Case]) {
    let styles: Vec<&str> = cases.iter().map(|(style, ..)| *style).collect();
    let (mut s, _dir, _) = opened("words.drawio", &file_with(&styles));
    let all = named(s.document().unwrap());
    assert_eq!(all.len(), cases.len());
    let first = saved(s.document().unwrap());
    for (shape, (style, master, rows)) in all.iter().zip(cases) {
        assert!(is_instance_of(s.document().unwrap(), shape, master), "{style}: an instance of {master}");
        assert_eq!(held(&mut s, shape.id, rows), owned(rows), "{style}: opened");
        assert_eq!(words(&first, shape.id), words_of_style(style), "{style}: {}", style_of(&first, &format!("s{}", shape.id)));
    }
    assert!(!first.contains("<UserObject"), "the open's rows are no data of the file's: {first}");
    let again = reopen(&first);
    let second = saved(&again);
    let (mut s, _dir, _) = opened("again.drawio", first.as_bytes());
    for (shape, (style, master, rows)) in named(s.document().unwrap()).iter().zip(cases) {
        assert!(is_instance_of(s.document().unwrap(), shape, master), "{style}: a second open is an instance of {master}");
        assert_eq!(held(&mut s, shape.id, rows), owned(rows), "{style}: opened again");
        assert_eq!(words(&second, shape.id), words_of_style(style), "{style}: saved again");
    }
}

#[test]
fn an_events_outline_and_symbol_open_in_its_shape_data_and_are_saved() {
    hold(EVENTS);
}

#[test]
fn a_tasks_markers_and_loop_keys_open_in_its_shape_data_and_are_saved() {
    hold(ACTIVITIES);
}

#[test]
fn a_gateways_kind_and_a_data_objects_role_open_in_their_shape_data_and_are_saved() {
    hold(GATEWAYS_AND_DATA);
}

/// Whether each geometry of the shape, and of every part below it, is drawn.
fn drawn_parts(doc: &Document, id: u32) -> Vec<(u32, bool)> {
    fn walk(doc: &Document, resolver: &Resolver<'_>, shape: &Shape, out: &mut Vec<(u32, bool)>) {
        let page = doc.first_foreground_page().unwrap().id;
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), shape.id).unwrap());
        for key in resolver.effective_sections(&sheet, "Geometry").unwrap_or_default() {
            let addr = CellAddr { section: Some(key), row: None, cell: CellName::new("NoShow") };
            let hidden = resolver.resolve(&sheet, &addr).and_then(|found| found.value.cell?.value.as_ref()?.number()).is_some_and(|n| n != 0.0);
            out.push((shape.master_shape.unwrap_or(0), !hidden));
        }
        for part in shape.children.iter().filter(|part| !part.del) {
            walk(doc, resolver, part, out);
        }
    }
    let page = doc.first_foreground_page().unwrap();
    let shape = page.shapes.iter().find(|shape| shape.id == id).unwrap();
    let mut out = Vec::new();
    walk(doc, &Resolver::new(doc), shape, &mut out);
    out
}

/// A master dropped in DiaCraft, with the values of `rows` given by the Shape Data.
fn drawn(master: &str, rows: &[(&str, &str)]) -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let made = run(&mut s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": 4.0, "y": 4.0}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    for (row, value) in rows {
        run(&mut s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
    }
    (s, id)
}

#[test]
fn an_opened_shape_shows_the_marks_its_own_master_shows_for_the_same_rows() {
    type Case = (&'static str, &'static str, &'static [(&'static str, &'static str)]);
    let cases: [Case; 5] = [
        ("event;outline=catching;symbol=timer;", "bpmn.intermediate-event", &[("BpmnTriggerOrResult", "Timer")]),
        (
            "event;outline=eventNonint;symbol=message;",
            "bpmn.start-event",
            &[("BpmnEventType", "Start (Non-Interrupting)"), ("BpmnTriggerOrResult", "Message")],
        ),
        ("task2;taskMarker=user;", "bpmn.task", &[("BpmnTaskType", "User")]),
        ("gateway2;outline=none;symbol=none;gwType=parallel;", "bpmn.gateway", &[("BpmnGatewayType", "Parallel")]),
        ("task2;bpmnShapeType=transaction;isLoopSub=1;", "bpmn.sub-process", &[("BpmnBoundaryType", "Transaction"), ("BpmnIsATransaction", "1")]),
    ];
    for (style, master, rows) in cases {
        let (s, _dir, _) = opened("marks.drawio", &file_with(&[style]));
        let id = named(s.document().unwrap())[0].id;
        let (made, made_id) = drawn(master, rows);
        assert_eq!(drawn_parts(s.document().unwrap(), id), drawn_parts(made.document().unwrap(), made_id), "{style}");
    }
}

#[test]
fn a_kind_chosen_in_diacraft_is_said_in_the_style_and_one_with_no_word_is_not() {
    let styles = ["event;outline=catching;symbol=timer;", "task2;taskMarker=user;", "gateway2;outline=none;symbol=none;gwType=parallel;"];
    let (mut s, _dir, _) = opened("changed.drawio", &file_with(&styles));
    let ids: Vec<u32> = named(s.document().unwrap()).iter().map(|shape| shape.id).collect();
    let choose = |s: &mut Session, at: usize, row: &str, value: &str| {
        run(s, "shapedata.set", json!({"id": ids[at], "row": row, "value": value}));
    };
    choose(&mut s, 0, "BpmnTriggerOrResult", "Message");
    choose(&mut s, 1, "BpmnTaskType", "Script");
    choose(&mut s, 2, "BpmnGatewayType", "Inclusive");
    let want = [
        words_of_style("event;outline=catching;symbol=message;"),
        words_of_style("task2;taskMarker=script;"),
        words_of_style("gateway2;outline=end;symbol=general;"),
    ];
    let xml = saved(s.document().unwrap());
    for (at, want) in want.into_iter().enumerate() {
        assert_eq!(words(&xml, ids[at]), want, "{}", style_of(&xml, &format!("s{}", ids[at])));
    }
    assert!(!xml.contains("<UserObject"), "a kind that the style says is no data: {xml}");
    choose(&mut s, 0, "BpmnEventType", "Intermediate (Throwing)");
    choose(&mut s, 1, "BpmnTaskType", "Instantiating Receive");
    choose(&mut s, 2, "BpmnGatewayType", "Exclusive");
    choose(&mut s, 2, "BpmnExclusiveType", "Event");
    let xml = saved(s.document().unwrap());
    assert_eq!(words(&xml, ids[0]), words_of_style("event;outline=throwing;symbol=message;"), "{}", style_of(&xml, &format!("s{}", ids[0])));
    assert_eq!(words(&xml, ids[1]), words_of_style("task2;"), "no word for it: {}", style_of(&xml, &format!("s{}", ids[1])));
    assert_eq!(words(&xml, ids[2]), words_of_style("gateway2;outline=catching;symbol=multiple;"), "{}", style_of(&xml, &format!("s{}", ids[2])));
    assert!(xml.contains("Instantiating Receive"), "a kind with no word stays as data of the shape: {xml}");
}

#[test]
fn a_sub_process_that_stops_being_a_transaction_is_saved_as_a_sub_process() {
    let (mut s, _dir, _) = opened("transaction.drawio", &file_with(&["task2;bpmnShapeType=transaction;isLoopSub=1;"]));
    let id = named(s.document().unwrap())[0].id;
    run(&mut s, "shapedata.set", json!({"id": id, "row": "BpmnIsATransaction", "value": false}));
    let xml = saved(s.document().unwrap());
    assert_eq!(words(&xml, id), words_of_style("task2;bpmnShapeType=subprocess;"), "{}", style_of(&xml, &format!("s{id}")));
    let (again, _dir, _) = opened("again.drawio", xml.as_bytes());
    let shape = named(again.document().unwrap())[0].clone();
    assert!(is_instance_of(again.document().unwrap(), &shape, "bpmn.sub-process"));
}

#[test]
fn a_trigger_the_event_may_not_have_and_a_word_of_no_kind_write_no_row_and_stay_for_the_save() {
    let cases: [(&str, &str); 4] = [
        ("event;outline=eventNonint;symbol=error;", "None"),
        ("event;outline=end;symbol=timer;", "None"),
        ("event;outline=catching;symbol=foo;", "None"),
        ("event;outline=boundNonint;symbol=cancel;", "None"),
    ];
    let styles: Vec<&str> = cases.iter().map(|(style, _)| *style).collect();
    let (mut s, _dir, _) = opened("refused.drawio", &file_with(&styles));
    let all = named(s.document().unwrap());
    let xml = saved(s.document().unwrap());
    for (shape, (style, trigger)) in all.iter().zip(cases) {
        let rows: [(&str, &str); 1] = [("BpmnTriggerOrResult", trigger)];
        assert_eq!(held(&mut s, shape.id, &rows), owned(&rows), "{style}");
        assert_eq!(words(&xml, shape.id), words_of_style(style), "{style}: {}", style_of(&xml, &format!("s{}", shape.id)));
    }
}

/// An exclusive gateway with its marker, made event-based in Shape Data, is saved as such and opens with that choice.
#[test]
fn an_exclusive_gateways_event_type_is_saved_and_opens_again() {
    let (mut s, _dir, _) = opened("event_gateway.drawio", &file_with(&["gateway2;outline=none;symbol=none;gwType=exclusive;"]));
    let id = named(s.document().unwrap())[0].id;
    run(&mut s, "shapedata.set", json!({"id": id, "row": "BpmnExclusiveType", "value": "Event"}));
    let xml = saved(s.document().unwrap());
    assert_eq!(words(&xml, id), words_of_style("gateway2;outline=catching;symbol=multiple;"), "{}", style_of(&xml, &format!("s{id}")));
    let (mut again, _dir, _) = opened("event_gateway_again.drawio", xml.as_bytes());
    let shape = named(again.document().unwrap())[0].clone();
    let rows = [("BpmnGatewayType", "Exclusive"), ("BpmnExclusiveType", "Event")];
    assert_eq!(held(&mut again, shape.id, &rows), owned(&rows));
}

/// A sub-process whose boundary is an event in Shape Data is saved as such and opens with that choice.
#[test]
fn a_sub_process_boundary_event_is_saved_and_opens_again() {
    let (mut s, _dir, _) = opened("boundary_event.drawio", &file_with(&["task2;bpmnShapeType=subprocess;"]));
    let id = named(s.document().unwrap())[0].id;
    run(&mut s, "shapedata.set", json!({"id": id, "row": "BpmnBoundaryType", "value": "Event"}));
    let xml = saved(s.document().unwrap());
    assert_eq!(words(&xml, id), words_of_style("task2;bpmnShapeType=subprocess;outline=eventInt;"), "{}", style_of(&xml, &format!("s{id}")));
    let (mut again, _dir, _) = opened("boundary_event_again.drawio", xml.as_bytes());
    let shape = named(again.document().unwrap())[0].clone();
    let rows = [("BpmnBoundaryType", "Event"), ("BpmnActivityType", "Sub-Process")];
    assert_eq!(held(&mut again, shape.id, &rows), owned(&rows));
}

/// A sub-process or transaction made a task in Shape Data is saved as a task and opens with that choice.
#[test]
fn a_task_made_of_a_sub_process_or_transaction_is_saved_as_a_task_and_opens_again() {
    for style in ["task2;bpmnShapeType=subprocess;", "task2;bpmnShapeType=transaction;isLoopSub=1;"] {
        let (mut s, _dir, _) = opened("task_again.drawio", &file_with(&[style]));
        let id = named(s.document().unwrap())[0].id;
        run(&mut s, "shapedata.set", json!({"id": id, "row": "BpmnActivityType", "value": "Task"}));
        let xml = saved(s.document().unwrap());
        assert_eq!(words(&xml, id), words_of_style("task2;taskMarker=abstract;"), "{style}: {}", style_of(&xml, &format!("s{id}")));
        let (mut again, _dir, _) = opened("task_again_again.drawio", xml.as_bytes());
        let shape = named(again.document().unwrap())[0].clone();
        let rows = [("BpmnActivityType", "Task")];
        assert_eq!(held(&mut again, shape.id, &rows), owned(&rows), "{style}");
    }
}

#[test]
fn a_word_of_a_mebibyte_writes_no_row_and_is_not_kept() {
    let long = format!("event;outline=catching;symbol={};", "m".repeat(1 << 20));
    let (mut s, _dir, _) = opened("long.drawio", &file_with(&[long.as_str()]));
    let shape = named(s.document().unwrap())[0].clone();
    let rows = [("BpmnTriggerOrResult", "None"), ("BpmnEventType", "Intermediate")];
    assert_eq!(held(&mut s, shape.id, &rows), owned(&rows));
    let xml = saved(s.document().unwrap());
    assert_eq!(key_of(&xml, &format!("s{}", shape.id), "symbol"), None);
}

/// Every element of the answer of `bpmn.graph` for the first page, by the kind and the words beside it.
fn kinds_of(s: &mut Session) -> Vec<Json> {
    let graph = run(s, "bpmn.graph", json!({"page": 1}));
    graph["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|element| {
            let mut told = element.clone();
            for key in ["shape", "name", "pool", "lane", "scope", "attached_to", "subprocess"] {
                told.as_object_mut().unwrap().remove(key);
            }
            told
        })
        .collect()
}

/// The names of the rules that Check Diagram finds broken, in order.
fn issues_of(s: &mut Session) -> Vec<String> {
    run(s, "process.check_diagram", json!({}));
    let told = run(s, "process.issues", json!({}));
    let mut names: Vec<String> = told["issues"].as_array().unwrap().iter().map(|issue| issue["name_u"].as_str().unwrap().to_owned()).collect();
    names.sort();
    names
}

#[test]
fn the_process_of_an_opened_diagram_is_that_of_the_same_diagram_drawn_in_diacraft() {
    type Step = (&'static str, &'static str, &'static [(&'static str, &'static str)]);
    let steps: [Step; 4] = [
        ("event;outline=standard;symbol=timer;", "start-event", &[("BpmnTriggerOrResult", "Timer")]),
        ("task2;taskMarker=user;", "task", &[("BpmnTaskType", "User")]),
        ("gateway2;outline=none;symbol=none;gwType=parallel;", "gateway", &[("BpmnGatewayType", "Parallel")]),
        ("event;outline=end;symbol=terminate;", "end-event", &[("BpmnTriggerOrResult", "Terminate")]),
    ];
    let styles: Vec<&str> = steps.iter().map(|(style, ..)| *style).collect();
    let (mut from_file, _dir, _) = opened("process.drawio", &file_with(&styles));
    let mut own = Session::isolated();
    run(&mut own, "file.new", json!({}));
    for (at, (_, master, rows)) in steps.iter().enumerate() {
        let x = 1.0 + 2.0 * f64::from(u32::try_from(at).unwrap());
        let made = run(&mut own, "shape.drop", json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": 1, "x": x, "y": 6.0}));
        let id = made["id"].as_u64().unwrap();
        for (row, value) in rows.iter() {
            run(&mut own, "shapedata.set", json!({"id": id, "row": row, "value": value}));
        }
    }
    assert_eq!(kinds_of(&mut from_file), kinds_of(&mut own));
    let opened_issues = issues_of(&mut from_file);
    let drawn_issues = issues_of(&mut own);
    assert!(opened_issues.iter().all(|name| drawn_issues.contains(name)), "{opened_issues:?} against {drawn_issues:?}");
}

#[test]
fn a_shape_made_in_diacraft_is_saved_by_its_outline() {
    let (s, id) = drawn("bpmn.intermediate-event", &[("BpmnTriggerOrResult", "Timer")]);
    let xml = saved(s.document().unwrap());
    assert!(!style_of(&xml, &format!("s{id}")).contains("mxgraph.bpmn"), "{}", style_of(&xml, &format!("s{id}")));
}
