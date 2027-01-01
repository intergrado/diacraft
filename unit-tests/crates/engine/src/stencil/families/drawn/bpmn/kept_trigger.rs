//! An event holds its trigger in seven rows that agree, and a change of its type keeps the trigger it takes away, to give it back.

use diacraft_doc::RowKey;

use super::activity::choose;
use super::event_type::{formula, no_trigger, notes, step_name, steps, triggered, undo, word, write_cell};
use super::figures::{FILES, reopened};
use super::*;
use crate::stencil::flowchart_tests::Dir;

/// The general row and the row of each of the six kinds of event.
const ROWS: [&str; 7] = [
    "BpmnTriggerOrResult",
    "BpmnTriggerOrResult_Start",
    "BpmnTriggerOrResult_Start_NonInterrupting",
    "BpmnTriggerOrResult_Intermediate",
    "BpmnTriggerOrResult_Intermediate_NonInterrupting",
    "BpmnTriggerOrResult_End_Throwing",
    "BpmnTriggerOrResult_End",
];

const WAYS: [Way; 2] = [Way::Menu, Way::ShapeData];

const END: (&str, &str) = ("End", "End");
const INTERMEDIATE: (&str, &str) = ("Intermediate", "Intermediate");
const THROWING: (&str, &str) = ("IntermediateThrowing", "Intermediate (Throwing)");

/// How a type of event is chosen.
#[derive(Clone, Copy, Debug)]
enum Way {
    Menu,
    ShapeData,
}

fn all_rows(s: &mut Session, id: u32) -> Vec<String> {
    ROWS.iter().map(|row| word(s, id, row)).collect()
}

fn every(word: &str) -> Vec<String> {
    vec![word.to_owned(); ROWS.len()]
}

/// The word that the event keeps for later, `None` for no row and for an empty one.
fn kept(s: &Session, id: u32) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(first_page(s)), id)?;
    let addr = CellAddr::in_row("User", None, RowKey::name("DiaCraftKeptTrigger"), "Value");
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr)?;
    found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).filter(|text| !text.is_empty())
}

/// Chooses the type `kind`, by the menu row `row` or in the Shape Data → the answer.
fn retype(s: &mut Session, id: u32, way: Way, (row, kind): (&str, &str)) -> Value {
    match way {
        Way::Menu => choose(s, id, row),
        Way::ShapeData => run(s, "shapedata.set", json!({ "id": id, "row": "BpmnEventType", "value": kind })),
    }
}

/// What a change takes back and what it brings again.
fn undo_and_redo(s: &mut Session, id: u32, before: (Vec<String>, Option<String>)) {
    let after = (all_rows(s, id), kept(s, id));
    undo(s);
    assert_eq!((all_rows(s, id), kept(s, id)), before, "one undo");
    run(s, "edit.redo", json!({}));
    assert_eq!((all_rows(s, id), kept(s, id)), after, "one redo");
}

/// Changes the type, checking that it is one step of the name that `way` gives → the answer.
fn one_step(s: &mut Session, id: u32, way: Way, to: (&str, &str)) -> Value {
    let (before, count) = ((all_rows(s, id), kept(s, id)), steps(s));
    let answer = retype(s, id, way, to);
    let name = match way {
        Way::Menu => "Shape Action",
        Way::ShapeData => "Shape Data",
    };
    assert_eq!((steps(s), step_name(s)), (count + 1, name.to_owned()), "{way:?}");
    undo_and_redo(s, id, before);
    answer
}

#[test]
fn a_message_that_an_end_event_has_stays() {
    for way in WAYS {
        let (mut s, shape) = triggered("Message");
        let answer = one_step(&mut s, shape, way, END);
        assert_eq!(notes(&answer), Vec::<String>::new(), "{way:?}");
        assert_eq!((all_rows(&mut s, shape), kept(&s, shape)), (every("Message"), None), "{way:?}");
    }
}

#[test]
fn a_timer_that_an_end_event_lacks_is_kept_and_comes_back_with_the_intermediate_event() {
    for way in WAYS {
        let (mut s, shape) = triggered("Timer");
        assert_eq!(all_rows(&mut s, shape), every("Timer"), "the menu writes every row");
        let answer = one_step(&mut s, shape, way, END);
        assert_eq!(notes(&answer), [no_trigger("Timer")], "{way:?}");
        assert_eq!((all_rows(&mut s, shape), kept(&s, shape)), (every("None"), Some("Timer".to_owned())), "{way:?}");
        let answer = one_step(&mut s, shape, way, INTERMEDIATE);
        assert_eq!(notes(&answer), ["The trigger is Timer again."], "{way:?}");
        assert_eq!((all_rows(&mut s, shape), kept(&s, shape)), (every("Timer"), None), "{way:?}");
    }
}

#[test]
fn a_timer_that_a_throwing_event_lacks_is_kept() {
    for way in WAYS {
        let (mut s, shape) = triggered("Timer");
        let answer = one_step(&mut s, shape, way, THROWING);
        assert_eq!(notes(&answer), [no_trigger("Timer")], "{way:?}");
        assert_eq!((all_rows(&mut s, shape), kept(&s, shape)), (every("None"), Some("Timer".to_owned())), "{way:?}");
    }
}

/// A type that lacks the kept trigger too keeps it for the next one.
#[test]
fn a_kept_trigger_stays_through_a_type_that_lacks_it() {
    let (mut s, shape) = triggered("Timer");
    retype(&mut s, shape, Way::Menu, END);
    let answer = retype(&mut s, shape, Way::Menu, THROWING);
    assert_eq!(notes(&answer), Vec::<String>::new());
    assert_eq!(kept(&s, shape), Some("Timer".to_owned()));
    retype(&mut s, shape, Way::Menu, INTERMEDIATE);
    assert_eq!((all_rows(&mut s, shape), kept(&s, shape)), (every("Timer"), None));
}

#[test]
fn a_type_change_of_an_event_without_a_trigger_keeps_nothing() {
    let (mut s, shape) = one("bpmn.intermediate-event");
    for way in WAYS {
        retype(&mut s, shape, way, END);
        assert_eq!((all_rows(&mut s, shape), kept(&s, shape)), (every("None"), None), "{way:?}");
        retype(&mut s, shape, way, INTERMEDIATE);
    }
}

#[test]
fn a_trigger_that_a_person_chooses_stays_and_the_kept_one_does_not_come_back() {
    let (mut s, shape) = triggered("Timer");
    retype(&mut s, shape, Way::Menu, END);
    choose(&mut s, shape, "Error");
    assert_eq!(kept(&s, shape), None);
    let answer = retype(&mut s, shape, Way::Menu, INTERMEDIATE);
    assert_eq!(notes(&answer), Vec::<String>::new());
    assert_eq!((all_rows(&mut s, shape), kept(&s, shape)), (every("Error"), None));
}

/// None too, and where no row changes: the step takes the kept word away alone.
#[test]
fn choosing_none_again_forgets_the_kept_trigger_in_one_step() {
    for way in WAYS {
        let (mut s, shape) = triggered("Timer");
        retype(&mut s, shape, Way::Menu, END);
        let count = steps(&s);
        let answer = match way {
            Way::Menu => choose(&mut s, shape, "NoTriggerResult"),
            Way::ShapeData => run(&mut s, "shapedata.set", json!({ "id": shape, "row": ROWS[0], "value": "None" })),
        };
        assert_eq!(answer["changed"], true, "{way:?}");
        assert_eq!((kept(&s, shape), steps(&s)), (None, count + 1), "{way:?}");
        retype(&mut s, shape, Way::Menu, INTERMEDIATE);
        assert_eq!(all_rows(&mut s, shape), every("None"), "{way:?}");
    }
}

#[test]
fn a_value_given_to_any_of_the_rows_goes_to_all_of_them() {
    for row in ROWS {
        let (mut s, shape) = one("bpmn.intermediate-event");
        run(&mut s, "shapedata.set", json!({ "id": shape, "row": row, "value": "Message" }));
        assert_eq!(all_rows(&mut s, shape), every("Message"), "{row}");
        assert_eq!(steps(&s), 2, "{row}: the drop and one step");
    }
}

#[test]
fn a_row_that_names_another_trigger_row_keeps_its_formula() {
    let (mut s, shape) = one("bpmn.intermediate-event");
    let link = "Prop.BpmnTriggerOrResult_End";
    write_cell(&mut s, shape, ROWS[1], link);
    choose(&mut s, shape, "Timer");
    assert_eq!(formula(&mut s, shape, ROWS[1]), link);
    assert_eq!(all_rows(&mut s, shape), every("Timer"));
}

#[test]
fn a_cell_written_by_name_changes_that_cell_alone() {
    let (mut s, shape) = triggered("Message");
    write_cell(&mut s, shape, ROWS[0], "\"Signal\"");
    assert_eq!(word(&mut s, shape, ROWS[0]), "Signal");
    assert_eq!(word(&mut s, shape, ROWS[3]), "Message");
}

#[test]
fn a_shape_with_only_some_of_the_rows_has_only_these_written() {
    let (mut s, shape) = one("bpmn.intermediate-event");
    let page = first_page(&s);
    for row in [ROWS[1], ROWS[2], ROWS[4], ROWS[5], ROWS[6]] {
        run(&mut s, "sheet.delete_row", json!({ "id": shape, "page": page, "section": "Property", "row": row }));
    }
    let listed = |s: &mut Session| {
        let fields = run(s, "shapedata.list", json!({ "id": shape, "hidden": true }))["fields"].as_array().unwrap().clone();
        let mut held: Vec<String> = fields.iter().filter_map(|f| f["row"].as_str()).filter(|r| r.starts_with(ROWS[0])).map(str::to_owned).collect();
        held.sort();
        held
    };
    choose(&mut s, shape, "Timer");
    retype(&mut s, shape, Way::Menu, END);
    assert_eq!((word(&mut s, shape, ROWS[0]), word(&mut s, shape, ROWS[3]), kept(&s, shape)), ("None".into(), "None".into(), Some("Timer".into())));
    retype(&mut s, shape, Way::ShapeData, INTERMEDIATE);
    assert_eq!((word(&mut s, shape, ROWS[0]), word(&mut s, shape, ROWS[3])), ("Timer".to_owned(), "Timer".to_owned()));
    assert_eq!(listed(&mut s), [ROWS[0], ROWS[3]], "no row is made");
}

/// The marker, the rings and the ticks are as they were.
#[test]
fn the_picture_after_the_way_back_is_the_picture_before_the_way_out() {
    for way in WAYS {
        let (mut s, shape) = triggered("Timer");
        let before = picture(&s);
        retype(&mut s, shape, way, END);
        assert!(difference(&before, &picture(&s)).is_some(), "{way:?}: the end event differs");
        retype(&mut s, shape, way, INTERMEDIATE);
        let after = picture(&s);
        assert!(before.rgba_premul == after.rgba_premul, "{way:?}: the same bytes, differs in {:?}", difference(&before, &after));
    }
}

#[test]
fn a_kept_trigger_is_saved_and_comes_back_after_a_reopen() {
    let dir = Dir::new();
    for name in FILES {
        let (mut s, shape) = triggered("Timer");
        retype(&mut s, shape, Way::Menu, END);
        let (mut again, shape) = reopened(&mut s, &dir, name);
        assert_eq!(kept(&again, shape), Some("Timer".to_owned()), "{name}");
        let answer = retype(&mut again, shape, Way::Menu, INTERMEDIATE);
        assert_eq!(notes(&answer), ["The trigger is Timer again."], "{name}");
        assert_eq!((all_rows(&mut again, shape), kept(&again, shape)), (every("Timer"), None), "{name}");
    }
}

#[test]
fn a_kept_trigger_goes_along_with_a_copy() {
    let (mut s, shape) = triggered("Timer");
    retype(&mut s, shape, Way::Menu, END);
    let copy = id_of(&json!({ "id": run(&mut s, "shape.duplicate", json!({ "ids": [shape] }))["ids"][0] }));
    assert_eq!(kept(&s, copy), Some("Timer".to_owned()));
    retype(&mut s, copy, Way::Menu, INTERMEDIATE);
    assert_eq!(all_rows(&mut s, copy), every("Timer"));
    assert_eq!(kept(&s, shape), Some("Timer".to_owned()), "the original keeps its own");
}

#[test]
fn change_shape_drops_the_kept_trigger_only_for_a_shape_that_is_no_event() {
    for (master, stays) in [("bpmn.task", false), ("bpmn.gateway", false), ("bpmn.start-event", true)] {
        let (mut s, shape) = triggered("Timer");
        retype(&mut s, shape, Way::Menu, END);
        let answer = run(&mut s, "shape.change", json!({ "ids": [shape], "master": master, "stencil": "bpmn" }));
        let new = id_of(&json!({ "id": answer["changed"][0] }));
        assert_eq!(kept(&s, new).is_some(), stays, "{master}: {answer}");
    }
}

/// The word is DiaCraft's own: neither export says it.
#[test]
fn a_bpmn_or_draw_io_export_does_not_write_the_kept_trigger() {
    let dir = Dir::new();
    let (mut s, shape) = triggered("Timer");
    retype(&mut s, shape, Way::Menu, END);
    let bpmn = dir.path("kept.bpmn");
    run(&mut s, "file.export", json!({ "path": bpmn }));
    let text = std::fs::read_to_string(&bpmn).unwrap();
    assert!(text.contains("endEvent"), "{text}");
    assert!(!text.contains("DiaCraftKeptTrigger") && !text.contains("timerEventDefinition"), "{text}");
    let drawio = dir.path("kept.drawio");
    run(&mut s, "file.save_as", json!({ "path": drawio, "compressed": false }));
    let text = std::fs::read_to_string(&drawio).unwrap();
    assert!(text.contains("mxGraphModel") && !text.contains("DiaCraftKeptTrigger"), "{text}");
}
