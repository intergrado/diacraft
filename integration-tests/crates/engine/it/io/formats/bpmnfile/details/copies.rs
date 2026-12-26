//! The details of copies, and of the shapes that a paste brings into another drawing: the `names` of an entry lead to the entries of the root elements, which
//! the clipboard takes along.

use super::*;

/// A compensation event that names the task it undoes.
fn compensation() -> String {
    let inside = concat!(
        r#"<bpmn:process id="p"><bpmn:task id="A" name="Undo it" isForCompensation="true"/>"#,
        r#"<bpmn:intermediateThrowEvent id="C" name="Roll back"><bpmn:compensateEventDefinition activityRef="A" waitForCompletion="false"/></bpmn:intermediateThrowEvent>"#,
        r#"</bpmn:process>"#,
    );
    composed(inside, "p", &[("A", 100, 100, 100, 80), ("C", 300, 122, 36, 36)], &[])
}

/// The values of the attribute `name` in `file`, in their order.
fn values(file: &str, name: &str) -> Vec<String> {
    let mark = format!(" {name}=\"");
    file.split(&mark).skip(1).map(|rest| rest.split('"').next().unwrap_or_default().to_owned()).collect()
}

/// The ids of the elements `tag` of `file`.
fn ids_of(file: &str, tag: &str) -> Vec<String> {
    let start = format!("<bpmn:{tag} id=\"");
    file.split(&start).skip(1).map(|rest| rest.split('"').next().unwrap_or_default().to_owned()).collect()
}

fn sorted(mut all: Vec<String>) -> Vec<String> {
    all.sort();
    all
}

/// Opens V7 and runs `command` over its shapes, then saves.
#[track_caller]
fn after(command: impl FnOnce(&mut Session, u32, u32)) -> (String, Json) {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &compensation());
    let (task, event) = (shape_of(doc(&s), 1, "A"), shape_of(doc(&s), 1, "C"));
    command(&mut s, task, event);
    save(&mut s, &dir, "out.bpmn")
}

fn duplicate(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "shape.duplicate", json!({"page": 1, "ids": ids}))
}

/// The tasks that the events of `file` name are the tasks of `file`, each once.
#[track_caller]
fn each_names_its_own(file: &str, answer: &Json, count: usize) {
    let named = sorted(values(file, "activityRef"));
    assert_eq!(named, sorted(ids_of(file, "task")), "{file}");
    assert_eq!(named.len(), count, "{file}");
    assert_eq!(left(answer), None);
}

#[test]
fn v7_a_copy_of_the_event_names_the_task_and_a_copy_of_both_names_the_copy() {
    let (file, answer) = after(|s, _, event| {
        duplicate(s, &[event]);
    });
    assert_eq!(values(&file, "activityRef"), ["A", "A"], "{file}");
    assert_eq!(left(&answer), None);

    let (file, answer) = after(|s, task, event| {
        duplicate(s, &[task, event]);
    });
    each_names_its_own(&file, &answer, 2);

    let (file, answer) = after(|s, task, event| {
        let group = run(s, "shape.group", json!({"page": 1, "ids": [task, event]}))["id"].as_u64().unwrap();
        duplicate(s, &[u32::try_from(group).unwrap()]);
    });
    each_names_its_own(&file, &answer, 2);

    let (file, answer) = after(|s, _, _| {
        run(s, "page.duplicate", json!({"id": 1}));
    });
    each_names_its_own(&file, &answer, 2);
}

#[test]
fn v7_a_third_pair_leaves_the_copies_without_a_name_and_a_deleted_task_takes_the_name() {
    let (file, answer) = after(|s, task, event| {
        duplicate(s, &[task, event]);
        duplicate(s, &[task, event]);
    });
    assert_eq!(values(&file, "activityRef"), ["A"], "{file}");
    assert_eq!(left(&answer).map(|(count, _)| count), Some(2), "{answer}");

    let (file, answer) = after(|s, task, _| {
        run(s, "shape.delete", json!({"page": 1, "ids": [task]}));
    });
    assert!(values(&file, "activityRef").is_empty() && file.contains(r#"waitForCompletion="false""#), "{file}");
    assert_eq!(left(&answer), counted(1, &["Roll back"]));
}

#[test]
fn v7_change_shape_and_a_cut_and_paste_into_a_new_drawing_keep_the_name() {
    let (file, answer) = after(|s, task, _| {
        run(s, "shape.change", json!({"page": 1, "ids": [task], "master": "bpmn.sub-process"}));
    });
    assert_eq!(values(&file, "activityRef"), ["A"], "{file}");
    assert_eq!(left(&answer), None);

    let (file, answer) = after(|s, task, event| {
        run(s, "edit.cut", json!({"page": 1, "ids": [task, event]}));
        *s = pasted_beside(s, "file.new", json!({}));
    });
    each_names_its_own(&file, &answer, 1);
    assert!(file.contains(r#"isForCompensation="true""#), "{file}");
}

/// The file: an event that waits for the message `Msg`, which is called `name` and names a data type.
fn waiting(name: &str) -> String {
    let inside = format!(
        concat!(
            r#"<bpmn:itemDefinition id="Item" structureRef="Order"/><bpmn:message id="Msg" name="{}" itemRef="Item"/>"#,
            r#"<bpmn:process id="p"><bpmn:startEvent id="S" name="Wait for it"><bpmn:messageEventDefinition messageRef="Msg"/></bpmn:startEvent></bpmn:process>"#
        ),
        name
    );
    composed(&inside, "p", &[("S", 100, 100, 36, 36)], &[])
}

/// Copies the event of the file that waits for `first`, pastes it into the drawing of the one that `opened` waits for, or into a new drawing, and saves.
fn pasted(first: &str, opened: Option<&str>) -> (String, Json) {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &waiting(first));
    let event = shape_of(doc(&s), 1, "S");
    run(&mut s, "edit.copy", json!({"page": 1, "ids": [event]}));
    let mut other = match opened {
        Some(name) => pasted_beside(&s, "file.open", json!({"path": dir.write("other.bpmn", waiting(name).as_bytes())})),
        None => pasted_beside(&s, "file.new", json!({})),
    };
    save(&mut other, &dir, "out.bpmn")
}

#[test]
fn v9_a_pasted_event_brings_its_message_along() {
    let (file, answer) = pasted("Paid", Some("Sent"));
    assert!(file.contains(r#"<bpmn:message id="Msg" name="Sent" itemRef="Item"/>"#), "{file}");
    assert!(file.contains(r#"<bpmn:message id="Msg_1" name="Paid" "#), "{file}");
    assert_eq!(sorted(values(&file, "messageRef")), ["Msg", "Msg_1"], "{file}");
    assert_eq!(left(&answer), None);

    let (file, _) = pasted("Paid", Some("Paid"));
    assert_eq!(ids_of(&file, "message"), ["Msg"], "{file}");
    assert_eq!(values(&file, "messageRef"), ["Msg", "Msg"], "{file}");

    let (file, answer) = pasted("Paid", None);
    assert_eq!(ids_of(&file, "message"), ["Msg"], "{file}");
    assert_eq!(ids_of(&file, "itemDefinition"), ["Item"], "{file}");
    assert_eq!(values(&file, "messageRef"), ["Msg"], "{file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn a_duplicate_of_an_event_names_the_same_message_and_the_file_has_it_once() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &waiting("Paid"));
    let event = shape_of(doc(&s), 1, "S");
    duplicate(&mut s, &[event]);
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(ids_of(&file, "message"), ["Msg"], "{file}");
    assert_eq!(values(&file, "messageRef"), ["Msg", "Msg"], "{file}");
    assert_eq!(left(&answer), None);
}
