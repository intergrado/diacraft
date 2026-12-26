//! The global tasks that call activities call (the last line of V14): one element with all in it, however many call it.

use super::after_edits::{changed, set};
use super::*;

/// What the file says of the global task, which is of the type `name`.
fn called(name: &str) -> String {
    let ports = concat!(
        r#"<bpmn:ioSpecification id="Io"><bpmn:dataInput id="In" name="order"/><bpmn:inputSet><bpmn:dataInputRefs>In</bpmn:dataInputRefs></bpmn:inputSet>"#,
        "<bpmn:outputSet/></bpmn:ioSpecification>"
    );
    format!(r#"<bpmn:{name} id="G" name="Check">{ports}</bpmn:{name}>"#)
}

/// A file of three activities that call one global task of the type `name`.
fn calls(name: &str) -> String {
    let call = |id: &str, text: &str| format!(r#"<bpmn:callActivity id="{id}" name="{text}" calledElement="G"/>"#);
    let steps = [call("A", "Check"), call("B", "Look"), call("C", "Try")].concat();
    let boxes = [("A", 100, 100, 100, 80), ("B", 300, 100, 100, 80), ("C", 500, 100, 100, 80)];
    composed(&format!(r#"{}<bpmn:process id="p">{steps}</bpmn:process>"#, called(name)), "p", &boxes, &[])
}

/// What the call activity `id` of `file` calls. `None` for one that calls nothing.
fn callee(file: &str, id: &str) -> Option<String> {
    let call = part(file, id);
    assert!(call.starts_with("<bpmn:callActivity "), "{call}");
    Some(call.split_once(r#" calledElement=""#)?.1.split('"').next()?.to_owned())
}

fn callees(file: &str) -> [Option<String>; 3] {
    ["A", "B", "C"].map(|id| callee(file, id))
}

fn all_call(names: [&str; 3]) -> [Option<String>; 3] {
    names.map(|name| Some(name.to_owned()))
}

#[test]
fn v14_calls_of_one_global_task_name_one_element_with_all_in_it() {
    for name in ["globalTask", "globalUserTask"] {
        let dir = Dir::new();
        let (mut s, told) = open(&dir, &calls(name));
        assert_eq!(noted(&told, "imported", "bpmn_details_left_out"), None);
        let (file, answer) = save(&mut s, &dir, "out.bpmn");
        assert_eq!(callees(&file), all_call(["G"; 3]), "{file}");
        assert!(flat(body(&file)).contains(&called(name)), "{file}");
        assert_eq!(file.matches(&format!("<bpmn:{name} ")).count(), 1, "{file}");
        assert_eq!(left(&answer), None);

        let other = Dir::new();
        let (mut again, _) = open(&other, &file);
        assert_eq!(save(&mut again, &other, "out.bpmn").0, file, "{name}");
    }
}

#[test]
fn a_call_of_another_type_of_task_calls_a_global_task_of_its_own() {
    for name in ["globalTask", "globalUserTask"] {
        let (file, answer) = changed(&calls(name), |doc| vec![set(doc, "C", "BpmnTaskType", "Script")]);
        assert_eq!(callees(&file), all_call(["G", "G", "C_called"]), "{file}");
        assert_eq!(part(&file, "C_called"), r#"<bpmn:globalScriptTask id="C_called" name="Try"/>"#);
        assert!(flat(body(&file)).contains(&called(name)), "{file}");
        assert_eq!(left(&answer), counted(1, &["Try"]));
    }
    // BPMN has no global task for a service, so the call names nothing.
    let (file, answer) = changed(&calls("globalTask"), |doc| vec![set(doc, "C", "BpmnTaskType", "Service")]);
    assert_eq!(callees(&file), [Some("G".to_owned()), Some("G".to_owned()), None], "{file}");
    assert_eq!(left(&answer), counted(1, &["Try"]));
    // The first type brings the global task back.
    let (file, answer) = changed(&calls("globalTask"), |doc| vec![set(doc, "C", "BpmnTaskType", "Script"), set(doc, "C", "BpmnTaskType", "None")]);
    assert_eq!((callees(&file), left(&answer)), (all_call(["G"; 3]), None), "{file}");
}

/// The notation has two words for a task without a type, and the one that a person gave goes into the file beside the element.
#[test]
fn the_word_for_a_task_of_no_type_comes_back_on_a_call() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &calls("globalTask"));
    let call = shape_of(doc(&s), 1, "B");
    run(&mut s, "shapedata.set", json!({"id": call, "row": "BpmnTaskType", "value": "Abstract"}));
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!((callees(&file), left(&answer)), (all_call(["G"; 3]), None), "{file}");
    let (mut again, _) = open(&Dir::new(), &file);
    for (element, word) in [("A", "None"), ("B", "Abstract")] {
        let id = shape_of(doc(&again), 1, element);
        assert_eq!(run(&mut again, "sheet.cell", json!({"page": 1, "id": id, "cell": "Prop.BpmnTaskType"}))["value"], word, "{element}");
    }
}

/// A copy calls what the first calls, and the one that calls it alone has it all.
#[test]
fn a_copy_of_a_call_shares_the_global_task_and_the_last_call_keeps_it() {
    let (file, answer) = changed(&calls("globalTask"), |doc| vec![("shape.duplicate", json!({"page": 1, "ids": [shape_of(doc, 1, "B")]}))]);
    assert_eq!((file.matches(r#" calledElement="G""#).count(), file.matches("<bpmn:globalTask ").count()), (4, 1), "{file}");
    assert_eq!(left(&answer), None);

    let (file, answer) =
        changed(&calls("globalTask"), |doc| vec![("shape.delete", json!({"page": 1, "ids": [shape_of(doc, 1, "A"), shape_of(doc, 1, "C")]}))]);
    assert_eq!(callee(&file, "B").as_deref(), Some("G"), "{file}");
    assert!(flat(body(&file)).contains(&called("globalTask")), "{file}");
    assert_eq!(left(&answer), None);
}

/// What the global task holds may be a secret, also when the call has none of it.
#[test]
fn no_answer_holds_what_a_global_task_says() {
    let dir = Dir::new();
    let (mut s, told) = open(&dir, &calls("globalTask").replace("order", SECRET));
    let (file, whole) = save(&mut s, &dir, "whole.bpmn");
    assert_eq!(file.matches(SECRET).count(), 1, "{file}");
    for element in ["A", "B", "C"] {
        let id = shape_of(doc(&s), 1, element);
        run(&mut s, "shapedata.set", json!({"id": id, "row": "BpmnTaskType", "value": "Script"}));
    }
    let (file, less) = save(&mut s, &dir, "less.bpmn");
    assert_eq!((file.matches(SECRET).count(), left(&less).map(|(count, _)| count)), (0, Some(3)), "{file}");
    for answer in [told, whole, less] {
        assert!(!answer.to_string().contains(SECRET), "{answer}");
    }
}
