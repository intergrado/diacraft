//! What a reader makes again of an element is not in DiaCraft's extension of a file, and is in the opened drawing all the same: the rows of an event's trigger,
//! the name of a pool's process with its blanks, what a data association ends on at an event, and the way from a call to a page that is empty yet.

use serde_json::json;

use super::journey::Journey;
use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::run;
use crate::support::native_common::{Dir, opened};

const TRIGGER_ROWS: [&str; 7] = [
    "BpmnTriggerOrResult",
    "BpmnTriggerOrResult_Start",
    "BpmnTriggerOrResult_Start_NonInterrupting",
    "BpmnTriggerOrResult_Intermediate",
    "BpmnTriggerOrResult_Intermediate_NonInterrupting",
    "BpmnTriggerOrResult_End_Throwing",
    "BpmnTriggerOrResult_End",
];

/// The BPMN file of `d`.
fn written(d: &mut Drawing) -> String {
    let dir = Dir::new();
    run(&mut d.s, "file.export", json!({"path": dir.path("a.bpmn")}));
    String::from_utf8(dir.read("a.bpmn")).unwrap()
}

fn drawing_of(file: &str) -> Drawing {
    let dir = Dir::new();
    Drawing::of(opened(&dir.write("a.bpmn", file.as_bytes())))
}

/// A file with the one element `element`.
fn file_of(element: &str) -> String {
    format!(
        r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:diacraft="urn:app.diacraft:extension" targetNamespace="urn:t"><bpmn:process id="p">{element}</bpmn:process></bpmn:definitions>"#
    )
}

/// What the row `row` of the one shape of `d` holds.
fn held(d: &mut Drawing, row: &str) -> String {
    let id = d.doc().pages.iter().next().unwrap().shapes.walk().next().unwrap().0.id;
    let cell = run(&mut d.s, "sheet.cell", json!({"page": 1, "id": id, "cell": format!("Prop.{row}")}));
    cell["value"].as_str().unwrap_or_else(|| panic!("no word in {cell}")).to_owned()
}

#[track_caller]
fn assert_triggers(d: &mut Drawing, word: &str) {
    assert_eq!(TRIGGER_ROWS.map(|row| held(d, row)), [word; 7]);
}

/// Each type of event, with a trigger that some of the rows' lists lack.
#[test]
fn no_row_of_a_trigger_is_in_the_file_and_all_are_in_the_opened_drawing() {
    for (master, kind, word) in [
        ("start-event", "Start", "Timer"),
        ("start-event", "Start (Non-Interrupting)", "Message"),
        ("intermediate-event", "Intermediate", "Timer"),
        ("intermediate-event", "Intermediate", "Link"),
        ("intermediate-event", "Intermediate (Non-Interrupting)", "Signal"),
        ("intermediate-event", "Intermediate (Throwing)", "Message"),
        ("intermediate-event", "Intermediate (Throwing)", "Parallel Multiple"),
        ("end-event", "End", "Terminate"),
        ("end-event", "End", "Error"),
    ] {
        let mut d = Drawing::new();
        let event = d.drop(1, master, "E");
        d.set(1, event, "BpmnEventType", kind);
        d.set(1, event, "BpmnTriggerOrResult", word);
        assert_triggers(&mut d, word);
        let file = written(&mut d);
        // The one word that no element of a throwing event says is in the general row.
        let count = usize::from(kind == "Intermediate (Throwing)" && word == "Parallel Multiple");
        assert_eq!(file.matches("BpmnTriggerOrResult").count(), count, "{kind} {word}: {file}");
        let mut again = drawing_of(&file);
        assert_triggers(&mut again, word);
        assert_eq!(held(&mut again, "BpmnEventType"), kind);
        let journey = Journey::of(&mut d);
        assert_eq!(journey.other_file(), None, "{kind} {word}");
        // An event of several triggers knows them by name once its file is opened, and did not before.
        assert!(count == 1 || journey.differences.is_empty(), "{kind} {word}: {:#?}", journey.differences);
    }
}

/// A file may say the rows all the same. It opens as one without them does, and a save leaves them out.
#[test]
fn a_file_that_says_the_rows_of_a_trigger_opens_as_one_that_does_not() {
    let event = |rows: &str| file_of(&format!(r#"<bpmn:startEvent id="s">{rows}<bpmn:timerEventDefinition/></bpmn:startEvent>"#));
    let rows: String = TRIGGER_ROWS[2..].iter().map(|row| format!(r#"<diacraft:row name="{row}" value="Timer"/>"#)).collect();
    let said = event(&format!("<bpmn:extensionElements><diacraft:shapeData>{rows}</diacraft:shapeData></bpmn:extensionElements>"));
    let [mut one, mut other] = [drawing_of(&said), drawing_of(&event(""))];
    assert_triggers(&mut one, "Timer");
    assert_triggers(&mut other, "Timer");
    let file = written(&mut one);
    assert_eq!(file.matches("BpmnTriggerOrResult").count(), 0, "{file}");
    assert_eq!(file, written(&mut other));
}

/// A row of another type of event that a person gave another word is that person's.
#[test]
fn a_row_with_a_word_of_its_own_comes_back() {
    let mut d = Drawing::new();
    let event = d.drop(1, "start-event", "E");
    d.set(1, event, "BpmnTriggerOrResult", "Timer");
    d.say(1, event, "BpmnTriggerOrResult_End", "Error");
    let file = written(&mut d);
    assert_eq!(file.matches(r#"name="BpmnTriggerOrResult_End" value="Error""#).count(), 1, "{file}");
    assert_eq!(file.matches("BpmnTriggerOrResult").count(), 1, "{file}");
    let mut again = drawing_of(&file);
    assert_eq!(TRIGGER_ROWS.map(|row| held(&mut again, row)), ["Timer", "Timer", "Timer", "Timer", "Timer", "Timer", "Error"]);
}

/// The blanks at the ends of the name of a pool's process are a part of it.
#[test]
fn the_name_of_a_process_keeps_its_blanks() {
    let file = file_of("").replace(r#"<bpmn:process id="p">"#, r#"<bpmn:process id="p" name=" two  words ">"#);
    let pool = r#"<bpmn:collaboration id="c"><bpmn:participant id="a" name="Shop" processRef="p"/></bpmn:collaboration><bpmn:process "#;
    let mut d = drawing_of(&file.replace("<bpmn:process ", pool));
    assert_eq!(written(&mut d).matches(r#"name=" two  words ""#).count(), 1);
    assert_eq!(Journey::of(&mut d).faults(), [""; 0]);
}

/// The input or the output that a save makes at an event for a data association, and the set that names it, are the writer's own: neither is kept as a technical detail of the event.
#[test]
fn data_into_an_event_and_out_of_one_leaves_nothing_behind() {
    // An intermediate event that waits for nothing is a throwing one in the file, and data only goes into such a one.
    for (event, kind, trigger, is_input) in [
        ("end-event", "End", "", true),
        ("intermediate-event", "Intermediate (Throwing)", "", true),
        ("intermediate-event", "Intermediate", "Timer", false),
        ("start-event", "Start", "", false),
    ] {
        let mut d = Drawing::new();
        let [store, event] = [d.drop(1, "data-store", "Pay"), d.drop(1, event, "")];
        d.set(1, event, "BpmnEventType", kind);
        if !trigger.is_empty() {
            d.set(1, event, "BpmnTriggerOrResult", trigger);
        }
        d.flow(1, "data-association", "", if is_input { [store, event] } else { [event, store] });
        let file = written(&mut d);
        assert_eq!(file.matches("<bpmn:inputSet ").count() + file.matches("<bpmn:outputSet ").count(), 1, "{kind}: {file}");
        assert_eq!(Journey::of(&mut d).faults(), [""; 0], "{kind}");
    }
}

/// A page on which nothing is drawn yet is written when a call leads to it, so that the link lasts.
#[test]
fn a_call_leads_to_a_page_on_which_nothing_is_drawn() {
    let mut d = Drawing::new();
    d.page("Payment");
    let call = d.drop(1, "call-activity", "Pay");
    d.lead(1, call, "Payment");
    let file = written(&mut d);
    assert_eq!((file.matches("<bpmn:process ").count(), file.matches("<bpmndi:BPMNDiagram ").count()), (2, 2), "{file}");
    assert_eq!(Journey::of(&mut d).faults(), [""; 0]);
}
